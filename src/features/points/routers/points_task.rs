use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use tracing::error;

use crate::{
    features::{
        core::errors::AppError,
        points::models::{PointsTaskWithCategory, TaskListParams, TaskListResponse},
    },
    startup::AppState,
};

pub async fn available_tasks(
    State(state): State<AppState>,
    Query(params): Query<TaskListParams>,
) -> Result<Response, AppError> {
    if params.page < 1 || params.page > 9999 {
        return Err(AppError::InvalidInput(
            "Page number must be between 1 and 9999.".to_string(),
        ));
    }
    let page = params.page;
    let limit = params.limit;
    let offset = (page - 1) * limit.as_u32();

    let mut transaction = match state.connect_pool.begin().await {
        Ok(t) => t,
        Err(err) => {
            error!(
                error.message = %err,
            );
            return Err(AppError::DatabaseConnection);
        }
    };

    let mut where_clauses = vec![
        "pt.deleted_at IS NULL".to_string(),
        "pt.available_stock > 0".to_string(),
        "(pt.expiration_time IS NULL OR pt.expiration_time > NOW())".to_string(),
    ];

    let mut query_params: Vec<String> = vec![];
    let mut param_count = 0;

    if let Some(category_id) = params.category_id {
        param_count += 1;
        where_clauses.push(format!("pt.category_id = ${}", param_count));
        query_params.push(category_id.to_string());
    }

    if let Some(search) = params.search {
        param_count += 1;
        where_clauses.push(format!(
            "pt.task_name ILIKE ${} OR pt.description ILIKE ${}",
            param_count, param_count
        ));
        query_params.push(format!("%{}%", search));
    }

    let where_clauses = where_clauses.join(" AND ");

    let count_query = format!(
        "SELECT COUNT(*) FROM points_task pt WHERE {}",
        where_clauses
    );

    let mut count_query_builder = sqlx::query_scalar::<_, i64>(&count_query);
    for param in &query_params {
        count_query_builder = count_query_builder.bind(param);
    }

    let total = count_query_builder.fetch_one(&mut *transaction).await?;

    let tasks_query = format!(
        r#"
        SELECT
            pt.id, pt.task_name, pt.description, pt.category_id,
            tc.category_name, pt.platform_logo_url, pt.points_reward,
            pt.available_stock, pt.created_at, pt.updated_at, pt.expiration_time
        FROM points_task pt
        LEFT JOIN task_category tc ON pt.category_id = tc.id
        WHERE {}
        ORDER BY pt.created_at DESC
        LIMIT ${} OFFSET ${}
        "#,
        where_clauses,
        param_count + 1,
        param_count + 2,
    );

    let mut tasks_query_builder = sqlx::query_as::<_, PointsTaskWithCategory>(&tasks_query);

    for param in &query_params {
        tasks_query_builder = tasks_query_builder.bind(param);
    }

    let tasks = tasks_query_builder
        .bind(limit.as_i32())
        .bind(i32::try_from(offset)?)
        .fetch_all(&mut *transaction)
        .await?;

    let total_pages = if total == 0 {
        1
    } else {
        ((total as f64) / (limit.as_f64()).ceil()) as i64
    };

    transaction.commit().await?;

    Ok((
        StatusCode::OK,
        Json(TaskListResponse {
            tasks,
            total,
            page,
            limit: limit.as_u32(),
            total_pages,
        }),
    )
        .into_response())
}
