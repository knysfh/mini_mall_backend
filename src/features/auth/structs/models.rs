use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::core::platform::Platform;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum TokenType {
    #[serde(rename = "access")]
    Access,
    #[serde(rename = "refresh")]
    Refresh,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub iss: String,
    pub sub: Uuid,
    pub jti: Uuid,
    pub iat: i64,
    pub exp: i64,
    pub token_type: TokenType,
    pub platform: Platform,
}

pub struct UserToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub platform: Platform,
    pub session_jti: Uuid,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub is_active: bool,
}

pub struct AuthUser {
    pub user_id: Uuid,
}
