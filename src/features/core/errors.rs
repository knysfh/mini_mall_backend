use std::num::TryFromIntError;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use sqlx::Error as SqlxError;
use thiserror::Error;
use tracing::error;

use crate::features::{auth::structs::errors::AuthError, core::models::GenericResponse};

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database connection error")]
    DatabaseConnection,
    #[error("Database query error")]
    DatabaseQuery,
    #[error("Failed to commit transaction")]
    DatabaseTransaction,
    #[error("Invalid username or password")]
    InvalidUsernameOrPassword,
    #[error("Password hashing error")]
    PasswordHash,
    #[error("Password is too short")]
    PasswordTooShort,
    #[error("Password is too weak")]
    PasswordTooWeak,
    #[error("Task joining error")]
    TaskJoin,
    #[error("Failed to generate and save token")]
    TokenGeneration,
    #[error("Unsupported device")]
    UnsupportedDevice,
    #[error("Username does not respect naming rules, username: {0}")]
    UsernameNotRespectingRules(String),
    #[error("Username length is invalid, username: {0}")]
    UsernameWrongSize(String),
    #[error("Invalid input, input: {0}")]
    InvalidInput(String),
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Missing Authorization header")]
    MissingAuthHeader,
    #[error("Invalid Authorization header format")]
    InvalidAuthHeaderFormat,
    #[error("Invalid JWT token")]
    InvalidJwtToken,
}

impl From<SqlxError> for AppError {
    fn from(err: SqlxError) -> Self {
        match err {
            SqlxError::Database(_) => AppError::DatabaseQuery,
            SqlxError::Io(_) | SqlxError::Tls(_) => AppError::DatabaseConnection,
            SqlxError::PoolTimedOut | SqlxError::PoolClosed => AppError::DatabaseConnection,
            SqlxError::RowNotFound => AppError::DatabaseQuery,
            _ => AppError::DatabaseQuery,
        }
    }
}

impl From<TryFromIntError> for AppError {
    fn from(err: TryFromIntError) -> Self {
        error!("Integer overflow for pagination: {}", err);
        AppError::InvalidInput("Pagination parameters are out of range.".to_string())
    }
}

impl From<AuthError> for AppError {
    fn from(err: AuthError) -> Self {
        match err {
            AuthError::TokenExpired => AppError::Unauthorized("Token has expired".to_string()),
            AuthError::InvalidSignature => {
                AppError::Unauthorized("Invalid token signature".to_string())
            }
            AuthError::MissingAuthHeader => {
                AppError::Unauthorized("Missing Authorization header".to_string())
            }
            _ => AppError::Unauthorized("Invalid access token".to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_response) = match self {
            AppError::DatabaseConnection => (
                StatusCode::INTERNAL_SERVER_ERROR,
                GenericResponse {
                    code: "DATABASE_CONNECTION".to_string(),
                    message: "Failed to get a transaction".to_string(),
                },
            ),
            AppError::DatabaseQuery => (
                StatusCode::INTERNAL_SERVER_ERROR,
                GenericResponse {
                    code: "DATABASE_QUERY".to_string(),
                    message: "Database query error".to_string(),
                },
            ),
            AppError::DatabaseTransaction => (
                StatusCode::INTERNAL_SERVER_ERROR,
                GenericResponse {
                    code: "DATABASE_TRANSACTION".to_string(),
                    message: "Failed to commit transaction".to_string(),
                },
            ),
            AppError::InvalidUsernameOrPassword => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "INVALID_USERNAME_OR_PASSWORD".to_string(),
                    message: "Invalid username or password".to_string(),
                },
            ),
            AppError::PasswordHash => (
                StatusCode::INTERNAL_SERVER_ERROR,
                GenericResponse {
                    code: "PASSWORD_HASH".to_string(),
                    message: "Failed to retrieve hashed password".to_string(),
                },
            ),
            AppError::PasswordTooShort => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "PASSWORD_TOO_SHORT".to_string(),
                    message: "This password is too short".to_string(),
                },
            ),
            AppError::PasswordTooWeak => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "PASSWORD_TOO_WEAK".to_string(),
                    message: "This password is too weak".to_string(),
                },
            ),
            AppError::TaskJoin => (
                StatusCode::INTERNAL_SERVER_ERROR,
                GenericResponse {
                    code: "ASYNC_TASK_FAILED".to_string(),
                    message: "Asynchronous task failed to run".to_string(),
                },
            ),
            AppError::TokenGeneration => (
                StatusCode::INTERNAL_SERVER_ERROR,
                GenericResponse {
                    code: "TOKEN_GENERATION".to_string(),
                    message: "Failed to generate and save token".to_string(),
                },
            ),
            AppError::UnsupportedDevice => (
                StatusCode::BAD_REQUEST,
                GenericResponse {
                    code: "UNSUPPORTED_DEVICE".to_string(),
                    message: "Unsupported device".to_string(),
                },
            ),
            AppError::UsernameNotRespectingRules(_) => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "USERNAME_NOT_RESPECTING_RULES".to_string(),
                    message: "This username is not respecting our rules".to_string(),
                },
            ),
            AppError::UsernameWrongSize(_) => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "USERNAME_WRONG_SIZE".to_string(),
                    message: "This username is too short or too long".to_string(),
                },
            ),
            AppError::InvalidInput(content) => (
                StatusCode::BAD_REQUEST,
                GenericResponse {
                    code: "INVALID_INPUT".to_string(),
                    message: format!("Invalid input, input: {}", content),
                },
            ),
            AppError::Unauthorized(content) => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "INVALID_JWT_TOKEN".to_string(),
                    message: format!("Invalid JWT token, {}", content),
                },
            ),
            AppError::MissingAuthHeader => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "MISSING_AUTH_HEADER".to_string(),
                    message: "Authorization header is required".to_string(),
                },
            ),
            AppError::InvalidAuthHeaderFormat => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "INVALID_AUTH_HEADER_FORMAT".to_string(),
                    message: "Authorization header must start with 'Bearer '".to_string(),
                },
            ),
            AppError::InvalidJwtToken => (
                StatusCode::UNAUTHORIZED,
                GenericResponse {
                    code: "INVALID_JWT_TOKEN".to_string(),
                    message: "Invalid or expired JWT token".to_string(),
                },
            ),
        };

        (status, Json(error_response)).into_response()
    }
}
