// src/models/error.rs

use actix_web::{HttpResponse, ResponseError};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    #[error("Kafka error: {0}")]
    Kafka(String),
    
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
    
    #[error("Cache error: {0}")]
    Cache(String),
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::Database(e) => {
                log::error!("Database error: {}", e);
                HttpResponse::InternalServerError().json(json!({"error": "Internal server error"}))
            }
            AppError::Validation(msg) => {
                HttpResponse::BadRequest().json(json!({"error": msg}))
            }
            AppError::NotFound(msg) => {
                HttpResponse::NotFound().json(json!({"error": msg}))
            }
            AppError::BadRequest(msg) => {
                HttpResponse::BadRequest().json(json!({"error": msg}))
            }
            AppError::Kafka(msg) | AppError::Cache(msg) => {
                log::error!("Service error: {}", msg);
                HttpResponse::InternalServerError().json(json!({"error": "Service temporarily unavailable"}))
            }
            AppError::Redis(e) => {
                log::error!("Redis error: {}", e);
                HttpResponse::InternalServerError().json(json!({"error": "Cache service error"}))
            }
        }
    }
}

pub type Result<T> = std::result::Result<T, AppError>;