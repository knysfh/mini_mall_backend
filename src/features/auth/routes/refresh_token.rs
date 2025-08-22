use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Extension, Json,
};
use secrecy::ExposeSecret;
use tracing::error;

use crate::{
    features::{
        auth::{
            helpers::token::generate_tokens,
            structs::{models::Claims, response::RefreshUserTokenResponse},
        },
        core::errors::AppError,
    },
    startup::AppState,
};

pub async fn refresh_user_token(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Response, AppError> {
    let mut transaction = state.connect_pool.begin().await?;

    let user_id: uuid::Uuid = claims.sub;
    let platform = claims.platform;

    let jwt_secret = state.jwt_secrty.expose_secret();
    let iss = state.iss.expose_secret();

    let (new_access_token, new_refresh_token) =
        match generate_tokens(jwt_secret, iss, user_id, platform, &mut *transaction).await {
            Ok(tokens) => tokens,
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

    let response_body = RefreshUserTokenResponse {
        code: "TOKEN_REFRESHED".to_string(),
        access_token: new_access_token,
        refresh_token: new_refresh_token,
    };

    Ok((StatusCode::OK, Json(response_body)).into_response())
}
