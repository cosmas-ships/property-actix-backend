// src/models/water_meter.rs

use chrono::{NaiveDate, DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct WaterMeter {
    pub id: Uuid,
    pub property_id: Uuid,
    pub month: NaiveDate,
    pub meter_number: Option<String>,
    pub previous_reading: Option<rust_decimal::Decimal>,
    pub current_reading: Option<rust_decimal::Decimal>,
    pub is_read: bool,
    pub reading_date: Option<NaiveDate>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateWaterMeter {
    pub property_id: Uuid,
    pub month: NaiveDate,
    pub meter_number: Option<String>,
    pub previous_reading: Option<f64>,
    pub current_reading: Option<f64>,
    pub is_read: Option<bool>,
    pub reading_date: Option<NaiveDate>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateWaterMeter {
    pub meter_number: Option<String>,
    pub previous_reading: Option<f64>,
    pub current_reading: Option<f64>,
    pub is_read: Option<bool>,
    pub reading_date: Option<NaiveDate>,
}