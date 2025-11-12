// src/models/property.rs

use chrono::{NaiveDate, DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Property {
    pub id: Uuid,
    pub name: String,
    pub town: String,
    pub total_rooms: i32,
    pub active_month: NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateProperty {
    #[validate(length(min = 1, message = "Name is required"))]
    pub name: String,
    
    #[validate(length(min = 1, message = "Town is required"))]
    pub town: String,
    
    #[validate(range(min = 0, message = "Total rooms must be non-negative"))]
    pub total_rooms: i32,
    
    pub active_month: Option<NaiveDate>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateProperty {
    #[validate(length(min = 1, message = "Name must not be empty"))]
    pub name: Option<String>,
    
    #[validate(length(min = 1, message = "Town must not be empty"))]
    pub town: Option<String>,
    
    #[validate(range(min = 0, message = "Total rooms must be non-negative"))]
    pub total_rooms: Option<i32>,
    
    pub active_month: Option<NaiveDate>,
}