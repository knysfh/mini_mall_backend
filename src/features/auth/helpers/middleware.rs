use crate::{
    features::{
        auth::helpers::token::{verify_access_token, verify_refresh_token},
        core::errors::AppError,
    },
    startup::AppState,
};
use axum::{
    extract::{Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};
use secrecy::ExposeSecret;

pub async fn access_token_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .ok_or(AppError::MissingAuthHeader)?;

    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::InvalidAuthHeaderFormat);
    }

    let token = &auth_header[7..];

    let claims = verify_access_token(
        token,
        &state.jwt_secrty.expose_secret(),
        &state.iss.expose_secret(),
    )?;

    let mut transaction = state.connect_pool.acquire().await?;

    let user_id: uuid::Uuid = claims.sub;
    let token_jti = claims.jti;
    let platform = claims.platform;

    let stored_token = sqlx::query!(
        "SELECT * FROM user_token WHERE user_id = $1 AND platform = $2",
        user_id,
        platform.to_string()
    )
    .fetch_optional(&mut *transaction)
    .await?;

    match stored_token {
        Some(token) => {
            if !token.is_active || token.session_jti != token_jti {
                return Err(AppError::InvalidJwtToken);
            }
        }
        None => {
            return Err(AppError::InvalidJwtToken);
        }
    }

    request.extensions_mut().insert(claims);

    Ok(next.run(request).await)
}

pub async fn refresh_token_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
        .ok_or(AppError::MissingAuthHeader)?;

    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::InvalidAuthHeaderFormat);
    }

    let token = &auth_header[7..];

    let claims = verify_refresh_token(
        token,
        &state.jwt_secrty.expose_secret(),
        &state.iss.expose_secret(),
    )?;

    let mut transaction = state.connect_pool.begin().await?;

    let user_id: uuid::Uuid = claims.sub;
    let token_jti = claims.jti;
    let platform = claims.platform;

    let stored_token = sqlx::query!(
        "SELECT * FROM user_token WHERE user_id = $1 AND platform = $2",
        user_id,
        platform.to_string()
    )
    .fetch_optional(&mut *transaction)
    .await?;

    match stored_token {
        Some(token) => {
            if !token.is_active || token.session_jti != token_jti {
                return Err(AppError::InvalidJwtToken);
            }
        }
        None => {
            return Err(AppError::InvalidJwtToken);
        }
    }

    request.extensions_mut().insert(claims);

    Ok(next.run(request).await)
}
