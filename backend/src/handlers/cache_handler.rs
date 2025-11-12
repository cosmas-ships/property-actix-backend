// src/handlers/cache_handler.rs

use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::models::{AppState, Result};

pub async fn clear_pattern(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let pattern = path.into_inner();
    state.cache.delete_pattern(&format!("{}*", pattern)).await?;

    Ok(HttpResponse::Ok().json(json!({
        "message": format!("Cache cleared for pattern: {}*", pattern)
    })))
}

pub async fn clear_all(state: web::Data<AppState>) -> Result<HttpResponse> {
    state.cache.delete_pattern("*").await?;

    Ok(HttpResponse::Ok().json(json!({
        "message": "All cache cleared"
    })))
}