use std::ops::DerefMut;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use secrecy::ExposeSecret;
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    features::{
        auth::{
            helpers::{
                password::{compute_password_hash, is_password_valid},
                token::generate_tokens,
                username::is_username_valid,
            },
            structs::{requests::UserRegisterRequest, response::UserRegisterResponse},
        },
        core::{
            errors::AppError,
            {models::GenericResponse, models::UserBasicInfo},
        },
    },
    startup::AppState,
};

pub async fn user_register(
    State(state): State<AppState>,
    Json(body): Json<UserRegisterRequest>,
) -> Result<Response, AppError> {
    if !body.platform.is_supported() {
        return Err(AppError::UnsupportedDevice);
    }

    let mut transaction = match state.connect_pool.begin().await {
        Ok(t) => t,
        Err(err) => {
            error!(
                error.message = %err,
            );
            return Err(AppError::DatabaseConnection);
        }
    };

    let username_lower = body.username.to_lowercase();
    let username_exists = sqlx::query_scalar!(
        r#"
        SELECT EXISTS(
           SELECT 1
        FROM user_basic_info
        WHERE username = $1
    ) AS "exists!"
    "#,
        username_lower
    )
    .fetch_one(&mut *transaction)
    .await;

    match username_exists {
        Ok(username_exists) => {
            if username_exists {
                let message = format!("User with username: {} already exists", username_lower);
                let error_response = GenericResponse {
                    code: "USER_ALREADY_EXISTS".to_string(),
                    message,
                };

                return Ok((StatusCode::CONFLICT, error_response.to_json()).into_response());
            }
        }
        Err(err) => {
            error!(
                error.message = %err,
            );
            return Err(AppError::DatabaseQuery);
        }
    }

    // Validate username
    if let Some(err) = is_username_valid(&body.username) {
        error!(
            error.message = %err,
        );
        return Err(err);
    }

    // Validate password
    if let Some(err) = is_password_valid(&body.password) {
        error!(
            error.message = %err,
        );
        return Err(err);
    }

    // Hash password
    let password_hash = match compute_password_hash(body.password) {
        Ok(hash) => hash,
        Err(err) => {
            error!(
                error.message = %err,
                error.chain = ?err.chain().skip(1).collect::<Vec<_>>(),
            );
            return Err(AppError::PasswordHash);
        }
    };

    let new_user = UserBasicInfo {
        id: Uuid::new_v4(),
        username: body.username,
        password: password_hash,
        created_at: Utc::now(),
    };

    let insert_user_info = sqlx::query!(
        r#"
        INSERT INTO user_basic_info(
            id,
            username,
            password,
            created_at
        )
        VALUES ($1, $2, $3, $4)"#,
        new_user.id,
        new_user.username,
        new_user.password,
        new_user.created_at,
    )
    .execute(transaction.deref_mut())
    .await;

    if let Err(err) = insert_user_info {
        error!(
            error.message = %err,
        );
        return Ok((
            StatusCode::INTERNAL_SERVER_ERROR,
            GenericResponse {
                code: "USER_INSERT".to_string(),
                message: "Failed to insert user into the database".to_string(),
            }
            .to_json(),
        )
            .into_response());
    }

    let jwt_secrty = state.jwt_secrty.expose_secret();
    let iss = state.iss.expose_secret();
    let (access_token, refresh_token) = match generate_tokens(
        jwt_secrty,
        iss,
        new_user.id,
        body.platform,
        &mut transaction,
    )
    .await
    {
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

    let register_response = UserRegisterResponse {
        code: "USER_REGISTERED".to_string(),
        access_token,
        refresh_token,
    };

    info!("User {:?} success creat account", new_user.username);
    Ok((StatusCode::CREATED, Json(register_response)).into_response())
}
