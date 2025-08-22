use axum::{
    middleware,
    routing::{delete, get, patch, post},
    Router,
};
use secrecy::SecretBox;
use sqlx::{postgres::PgPoolOptions, PgPool, Pool, Postgres};
use tokio::net::TcpListener;

use crate::{
    configuration::{DatabaseSettings, Settings},
    features::{
        auth::{
            access_token_middleware, refresh_token_middleware,
            routes::{refresh_user_token, user_login, user_register},
        },
        points::routers::points_task::available_tasks,
    },
};

pub fn get_connection_pool(database_settings: DatabaseSettings) -> PgPool {
    PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_millis(
            database_settings.timeout_milliseconds,
        ))
        .connect_lazy_with(database_settings.with_db())
}

pub struct Application {
    port: u16,
    server: Server,
}

pub struct Server {
    listener: TcpListener,
    router: Router,
}

#[derive(Clone, Debug)]
pub struct AppState {
    pub connect_pool: Pool<Postgres>,
    pub jwt_secrty: SecretBox<str>,
    pub iss: SecretBox<str>,
}

impl Application {
    pub async fn build(configuration: Settings) -> Result<Self, anyhow::Error> {
        let connect_pool = get_connection_pool(configuration.database);
        let address = format!(
            "{}:{}",
            configuration.application.host, configuration.application.port
        );
        let listener = TcpListener::bind(address).await?;
        let jwt_secrty = SecretBox::new(configuration.application.jwt_secret.into());
        let iss = SecretBox::new(configuration.application.iss.into());
        let share_state = AppState {
            connect_pool,
            jwt_secrty,
            iss,
        };

        let port = listener.local_addr()?.port();

        let public_auth_router = Router::new()
            .route("/register", post(user_register))
            .route("/login", post(user_login))
            .route("/logout", post(|| async { "Logout" }))
            .route(
                "/recovery/send-code",
                post(|| async { "Send code for reset password" }),
            )
            .route("/recovery/verify-code", post(|| async { "verify code" }))
            .route("/recovery/verify-2fa", post(|| async { "verify 2fa" }));

        let refresh_token_router = Router::new()
            .route("/tokens/refresh", get(refresh_user_token))
            .route_layer(middleware::from_fn_with_state(
                share_state.clone(),
                refresh_token_middleware,
            ));

        let auth_router = public_auth_router.merge(refresh_token_router);

        let user_router: Router<AppState> = Router::new()
            .route("/profile", get(|| async { "Get Profile" }))
            .route("/profile", patch(|| async { "Update Profile Partially" }))
            .route("/password/change", post(|| async { "Change password" }))
            .route("/2fa/status", get(|| async { "Get 2fa status" }))
            .route("/2fa/enable", post(|| async { "Enable 2fa" }))
            .route("/2fa/disable", post(|| async { "Disable 2fa" }));

        let points_tasks_router = Router::new()
            .route("/tasks", get(available_tasks))
            .route("/tasks/:id", get(|| async { "Get points task detail" }))
            .route(
                "/tasks/:id/complete",
                post(|| async { "Complete task and earn points" }),
            )
            .route(
                "/earning-history",
                get(|| async { "Get points earning history" }),
            );

        let welfare_shop_router = Router::new()
            .route("/items", get(|| async { "Get welfare items" }))
            .route("/items/:id", get(|| async { "Get welfare item detail" }))
            .route("/redeem", post(|| async { "Redeem welfare item" }))
            .route("/redeem-history", get(|| async { "Get redeem history" }));

        let cart_router = Router::new()
            .route("/", get(|| async { "Get cart items" }))
            .route("/add", post(|| async { "Add item to cart" }))
            .route("/update/:id", patch(|| async { "Update cart item" }))
            .route("/remove/:id", delete(|| async { "Remove item from cart" }))
            .route("/clear", delete(|| async { "Clear cart" }));

        let order_router = Router::new()
            .route("/", get(|| async { "Get user orders" }))
            .route("/:id", get(|| async { "Get order detail" }))
            .route("/create", post(|| async { "Create order" }))
            .route("/:id/cancel", post(|| async { "Cancel order" }))
            .route("/:id/pay", post(|| async { "Pay order" }));

        let protected_router = Router::new()
            .nest("/user", user_router)
            .nest("/points-shop", points_tasks_router)
            .nest("/welfare-shop", welfare_shop_router)
            .nest("/cart", cart_router)
            .nest("/orders", order_router)
            .layer(middleware::from_fn_with_state(
                share_state.clone(),
                access_token_middleware,
            ));

        let api_router = Router::new()
            .nest("/auth", auth_router)
            .nest("/", protected_router);

        let router = Router::new()
            .nest("/api/v1", api_router)
            .with_state(share_state);
        let server = Server { listener, router };
        Ok(Self { port, server })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub async fn run_until_stopped(self) -> Result<(), std::io::Error> {
        axum::serve(self.server.listener, self.server.router).await
    }
}
