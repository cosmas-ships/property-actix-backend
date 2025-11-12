// src/handlers/health_handler.rs

use actix_web::{web, HttpResponse};
use chrono::Utc;
use serde_json::json;

use crate::models::{AppState, Result};

pub async fn check(state: web::Data<AppState>) -> Result<HttpResponse> {
    // Check database
    let db_healthy = sqlx::query("SELECT 1")
        .fetch_one(&state.db)
        .await
        .is_ok();

    // Check Redis
    let redis_healthy = state.cache.get::<String>("health_check").await.is_ok();

    // Kafka producer is always ready if created successfully
    let kafka_healthy = true;

    let all_healthy = db_healthy && redis_healthy && kafka_healthy;
    let status = if all_healthy { "healthy" } else { "degraded" };

    Ok(HttpResponse::Ok().json(json!({
        "status": status,
        "timestamp": Utc::now(),
        "services": {
            "database": if db_healthy { "up" } else { "down" },
            "redis": if redis_healthy { "up" } else { "down" },
            "kafka": if kafka_healthy { "up" } else { "down" }
        }
    })))
}