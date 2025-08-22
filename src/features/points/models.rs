use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct PointsTask {
    pub id: Uuid,
    pub task_name: String,
    pub description: String,
    pub category_id: Uuid,
    pub platform_logo_url: String,
    pub points_reward: i64,
    pub available_stock: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub updated_by: Option<Uuid>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub expiration_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct TaskCategory {
    pub id: Uuid,
    pub category_name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub updated_by: Option<Uuid>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PointsTaskWithCategory {
    pub id: Uuid,
    pub task_name: String,
    pub description: Option<String>,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub platform_logo_url: Option<String>,
    pub points_reward: i64,
    pub available_stock: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expiration_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskListResponse {
    pub tasks: Vec<PointsTaskWithCategory>,
    pub total: i64,
    pub page: u32,
    pub limit: u32,
    pub total_pages: i64,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(try_from = "u32")]
pub enum PageLimit {
    Small = 10,
    Medium = 30,
    Large = 50,
}

impl PageLimit {
    pub fn as_u32(&self) -> u32 {
        *self as u32
    }

    pub fn as_i32(&self) -> i32 {
        self.as_u32() as i32
    }

    pub fn as_f64(&self) -> f64 {
        self.as_u32() as f64
    }
}

impl Default for PageLimit {
    fn default() -> Self {
        PageLimit::Small
    }
}

impl TryFrom<u32> for PageLimit {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            10 => Ok(PageLimit::Small),
            30 => Ok(PageLimit::Medium),
            50 => Ok(PageLimit::Large),
            _ => Err(format!(
                "limit must be one of: 10, 30, 50, but got {}",
                value
            )),
        }
    }
}

const fn default_page() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
pub struct TaskListParams {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default)]
    pub limit: PageLimit,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
}
