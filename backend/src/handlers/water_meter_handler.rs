// src/handlers/water_meter_handler.rs

use actix_web::{web, HttpResponse};
use uuid::Uuid;
use validator::Validate;
use chrono::{NaiveDate}; 

use crate::models::{
    AppState, CreateWaterMeter, UpdateWaterMeter, WaterMeter, WaterMeterEvent, Result, AppError,
};

pub async fn create(
    state: web::Data<AppState>,
    data: web::Json<CreateWaterMeter>,
) -> Result<HttpResponse> {
    data.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let property_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM property_mgmt.properties WHERE id = $1)"
    )
    .bind(data.property_id)
    .fetch_one(&state.db)
    .await?;

    if !property_exists {
        return Err(AppError::BadRequest("Property does not exist".to_string()));
    }

    let meter = sqlx::query_as::<_, WaterMeter>(
        r#"
        INSERT INTO property_mgmt.water_meters 
            (property_id, month, meter_number, previous_reading, current_reading, is_read, reading_date)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#,
    )
    .bind(data.property_id)
    .bind(data.month)
    .bind(&data.meter_number)
    .bind(data.previous_reading)
    .bind(data.current_reading)
    .bind(data.is_read.unwrap_or(false))
    .bind(data.reading_date)
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate key") {
            AppError::BadRequest(
                "Water meter for this property, month, and meter number already exists".to_string()
            )
        } else {
            AppError::Database(e)
        }
    })?;

    // Publish to Kafka
    state.kafka.publish_event(
        "water-meter-events",
        &meter.id.to_string(),
        &WaterMeterEvent::MeterCreated { meter: meter.clone() }
    ).await.ok();

    // If reading is recorded, publish consumption event
    if meter.is_read {
        if let (Some(current), Some(previous)) = (meter.current_reading, meter.previous_reading) {
            let consumption = current - previous;
            state.kafka.publish_event(
                "water-consumption-events",
                &meter.property_id.to_string(),
                &WaterMeterEvent::ReadingRecorded {
                    meter_id: meter.id,
                    property_id: meter.property_id,
                    current_reading: current.to_string().parse().unwrap_or(0.0),
                    previous_reading: previous.to_string().parse().unwrap_or(0.0),
                    consumption: consumption.to_string().parse().unwrap_or(0.0),
                    month: meter.month,
                }
            ).await.ok();
        }
    }

    // Cache the meter
    let cache_key = format!("water_meter:{}", meter.id);
    state.cache.set(&cache_key, &meter, 3600).await.ok();
    state.cache.delete_pattern("water_meters:*").await.ok();

    Ok(HttpResponse::Created().json(meter))
}

pub async fn list(
    state: web::Data<AppState>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let property_id = query.get("property_id").and_then(|s| Uuid::parse_str(s).ok());
    let month = query.get("month").and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
    
    // Build cache key
    let cache_key = match (property_id, month) {
        (Some(pid), Some(m)) => format!("water_meters:property:{}:month:{}", pid, m),
        (Some(pid), None) => format!("water_meters:property:{}", pid),
        (None, Some(m)) => format!("water_meters:month:{}", m),
        (None, None) => "water_meters:all".to_string(),
    };

    // Try cache first
    if let Ok(Some(cached)) = state.cache.get::<Vec<WaterMeter>>(&cache_key).await {
        log::info!("Cache hit for water meters: {}", cache_key);
        return Ok(HttpResponse::Ok().json(cached));
    }

    let mut sql = String::from("SELECT * FROM property_mgmt.water_meters WHERE 1=1");
    
    if property_id.is_some() {
        sql.push_str(" AND property_id = $1");
    }
    if month.is_some() {
        let param_num = if property_id.is_some() { 2 } else { 1 };
        sql.push_str(&format!(" AND month = ${}", param_num));
    }
    
    sql.push_str(" ORDER BY month DESC, created_at DESC");

    let mut qry = sqlx::query_as::<_, WaterMeter>(&sql);
    
    if let Some(pid) = property_id {
        qry = qry.bind(pid);
    }
    if let Some(m) = month {
        qry = qry.bind(m);
    }

    let meters = qry.fetch_all(&state.db).await?;

    // Cache for 5 minutes
    state.cache.set(&cache_key, &meters, 300).await.ok();

    Ok(HttpResponse::Ok().json(meters))
}

pub async fn get(
    state: web::Data<AppState>,
    meter_id: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let id = meter_id.into_inner();
    let cache_key = format!("water_meter:{}", id);

    // Try cache first
    if let Ok(Some(cached)) = state.cache.get::<WaterMeter>(&cache_key).await {
        log::info!("Cache hit for water meter {}", id);
        return Ok(HttpResponse::Ok().json(cached));
    }

    let meter = sqlx::query_as::<_, WaterMeter>(
        "SELECT * FROM property_mgmt.water_meters WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Water meter not found".to_string()))?;

    // Cache for 1 hour
    state.cache.set(&cache_key, &meter, 3600).await.ok();

    Ok(HttpResponse::Ok().json(meter))
}

pub async fn update(
    state: web::Data<AppState>,
    meter_id: web::Path<Uuid>,
    data: web::Json<UpdateWaterMeter>,
) -> Result<HttpResponse> {
    data.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let id = meter_id.into_inner();

    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM property_mgmt.water_meters WHERE id = $1)"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    if !exists {
        return Err(AppError::NotFound("Water meter not found".to_string()));
    }

    let mut query = String::from("UPDATE property_mgmt.water_meters SET updated_at = now()");
    let mut param_count = 1;
    
    if data.meter_number.is_some() {
        param_count += 1;
        query.push_str(&format!(", meter_number = ${}", param_count));
    }
    if data.previous_reading.is_some() {
        param_count += 1;
        query.push_str(&format!(", previous_reading = ${}", param_count));
    }
    if data.current_reading.is_some() {
        param_count += 1;
        query.push_str(&format!(", current_reading = ${}", param_count));
    }
    if data.is_read.is_some() {
        param_count += 1;
        query.push_str(&format!(", is_read = ${}", param_count));
    }
    if data.reading_date.is_some() {
        param_count += 1;
        query.push_str(&format!(", reading_date = ${}", param_count));
    }
    
    query.push_str(" WHERE id = $1 RETURNING *");

    let mut qry = sqlx::query_as::<_, WaterMeter>(&query).bind(id);
    
    if let Some(meter_number) = &data.meter_number {
        qry = qry.bind(meter_number);
    }
    if let Some(previous_reading) = data.previous_reading {
        qry = qry.bind(previous_reading);
    }
    if let Some(current_reading) = data.current_reading {
        qry = qry.bind(current_reading);
    }
    if let Some(is_read) = data.is_read {
        qry = qry.bind(is_read);
    }
    if let Some(reading_date) = data.reading_date {
        qry = qry.bind(reading_date);
    }

    let meter = qry.fetch_one(&state.db).await?;

    // Publish to Kafka
    state.kafka.publish_event(
        "water-meter-events",
        &meter.id.to_string(),
        &WaterMeterEvent::MeterUpdated { meter: meter.clone() }
    ).await.ok();

    // If reading was just recorded, publish consumption event
    if meter.is_read && data.current_reading.is_some() {
        if let (Some(current), Some(previous)) = (meter.current_reading, meter.previous_reading) {
            let consumption = current - previous;
            state.kafka.publish_event(
                "water-consumption-events",
                &meter.property_id.to_string(),
                &WaterMeterEvent::ReadingRecorded {
                    meter_id: meter.id,
                    property_id: meter.property_id,
                    current_reading: current.to_string().parse().unwrap_or(0.0),
                    previous_reading: previous.to_string().parse().unwrap_or(0.0),
                    consumption: consumption.to_string().parse().unwrap_or(0.0),
                    month: meter.month,
                }
            ).await.ok();
        }
    }

    // Update cache
    let cache_key = format!("water_meter:{}", meter.id);
    state.cache.set(&cache_key, &meter, 3600).await.ok();
    state.cache.delete_pattern("water_meters:*").await.ok();

    Ok(HttpResponse::Ok().json(meter))
}

pub async fn delete(
    state: web::Data<AppState>,
    meter_id: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let id = meter_id.into_inner();

    let result = sqlx::query("DELETE FROM property_mgmt.water_meters WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Water meter not found".to_string()));
    }

    // Publish to Kafka
    state.kafka.publish_event(
        "water-meter-events",
        &id.to_string(),
        &WaterMeterEvent::MeterDeleted { meter_id: id }
    ).await.ok();

    // Invalidate caches
    let cache_key = format!("water_meter:{}", id);
    state.cache.delete(&cache_key).await.ok();
    state.cache.delete_pattern("water_meters:*").await.ok();

    Ok(HttpResponse::NoContent().finish())
}
