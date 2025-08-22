use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use secrecy::ExposeSecret;
use tracing::error;

use crate::{
    features::{
        auth::{
            helpers::{
                authentication::{validate_credentials, Credentials},
                token::generate_tokens,
            },
            structs::{requests::UserLoginRequest, response::UserLoginResponse},
        },
        core::errors::AppError,
    },
    startup::AppState,
};

pub async fn user_login(
    State(state): State<AppState>,
    Json(body): Json<UserLoginRequest>,
) -> Result<Response, AppError> {
    let mut transaction = state.connect_pool.begin().await?;
    let credentials = Credentials {
        username: body.username.to_lowercase(),
        password: body.password.into(),
    };

    let user_id = match validate_credentials(credentials, &mut transaction).await {
        Ok(user_id) => user_id,
        Err(err) => {
            error!(
                error.message = %err,
                error.chain = ?err.chain().skip(1).collect::<Vec<_>>(),
            );
            return Err(AppError::InvalidUsernameOrPassword);
        }
    };
    let jwt_secrty = state.jwt_secrty.expose_secret();
    let iss = state.iss.expose_secret();
    let (access_token, refresh_token) =
        match generate_tokens(jwt_secrty, iss, user_id, body.platform, &mut transaction).await {
            Ok((access_token, refresh_token)) => (access_token, refresh_token),
            Err(err) => {
                error!(
                    error.message = %err,
                    error.chain = ?err.chain().skip(1).collect::<Vec<_>>(),
                );
                return Err(AppError::TokenGeneration);
            }
        };
    if let Err(err) = transaction.commit().await {
        error!(error.message = %err, "Failed to commit the transaction");
        return Err(AppError::DatabaseTransaction);
    }

    Ok((
        StatusCode::OK,
        Json(UserLoginResponse {
            code: "USER_LOGGED_IN".to_string(),
            access_token: access_token.to_string(),
            refresh_token: refresh_token.to_string(),
        }),
    )
        .into_response())
}
