// src/models/mod.rs

pub mod property;
pub mod water_meter;
pub mod events;
pub mod error;

use sqlx::PgPool;
use crate::kafka::producer::KafkaProducer;
use crate::redis::client::CacheService;

pub struct AppState {
    pub db: PgPool,
    pub kafka: KafkaProducer,
    pub cache: CacheService,
}

pub use error::{AppError, Result};
pub use property::{Property, CreateProperty, UpdateProperty};
pub use water_meter::{WaterMeter, CreateWaterMeter, UpdateWaterMeter};
pub use events::{PropertyEvent, WaterMeterEvent};