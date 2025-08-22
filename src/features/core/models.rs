use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct UserBasicInfo {
    pub id: Uuid,
    pub username: String,
    pub password: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct GenericResponse {
    pub code: String,
    pub message: String,
}

impl GenericResponse {
    pub fn to_json(self) -> Json<GenericResponse> {
        Json(self)
    }
}
