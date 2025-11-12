// src/models/events.rs

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use super::{Property, WaterMeter};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "event_type", rename_all = "snake_case")]
pub enum PropertyEvent {
    PropertyCreated { property: Property },
    PropertyUpdated { property: Property },
    PropertyDeleted { property_id: Uuid },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "event_type", rename_all = "snake_case")]
pub enum WaterMeterEvent {
    MeterCreated { meter: WaterMeter },
    MeterUpdated { meter: WaterMeter },
    MeterDeleted { meter_id: Uuid },
    ReadingRecorded { 
        meter_id: Uuid,
        property_id: Uuid,
        current_reading: f64,
        previous_reading: f64,
        consumption: f64,
        month: NaiveDate,
    },
}