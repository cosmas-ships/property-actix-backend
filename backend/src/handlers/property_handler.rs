// src/handlers/property_handler.rs

use actix_web::{web, HttpResponse};
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;
use chrono::{ Datelike}; 

use crate::models::{
    AppState, CreateProperty, UpdateProperty, Property, PropertyEvent, Result, AppError,
};

pub async fn create(
    state: web::Data<AppState>,
    data: web::Json<CreateProperty>,
) -> Result<HttpResponse> {
    data.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let active_month = data.active_month.unwrap_or_else(|| {
        let now = Utc::now().naive_utc().date();
        chrono::NaiveDate::from_ymd_opt(now.year(), now.month(), 1).unwrap()
    });

    let property = sqlx::query_as::<_, Property>(
        r#"
        INSERT INTO property_mgmt.properties 
            (name, town, total_rooms, active_month)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#,
    )
    .bind(&data.name)
    .bind(&data.town)
    .bind(data.total_rooms)
    .bind(active_month)
    .fetch_one(&state.db)
    .await?;

    // Publish to Kafka
    state.kafka.publish_event(
        "property-events",
        &property.id.to_string(),
        &PropertyEvent::PropertyCreated { property: property.clone() }
    ).await.ok();

    // Cache the property
    let cache_key = format!("property:{}", property.id);
    state.cache.set(&cache_key, &property, 3600).await.ok();
    state.cache.delete("properties:all").await.ok();

    Ok(HttpResponse::Created().json(property))
}

pub async fn list(state: web::Data<AppState>) -> Result<HttpResponse> {
    let cache_key = "properties:all";
    
    // Try cache first
    if let Ok(Some(cached)) = state.cache.get::<Vec<Property>>(cache_key).await {
        log::info!("Cache hit for properties list");
        return Ok(HttpResponse::Ok().json(cached));
    }

    // Cache miss - fetch from database
    let properties = sqlx::query_as::<_, Property>(
        "SELECT * FROM property_mgmt.properties ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    // Cache for 5 minutes
    state.cache.set(cache_key, &properties, 300).await.ok();

    Ok(HttpResponse::Ok().json(properties))
}

pub async fn get(
    state: web::Data<AppState>,
    property_id: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let id = property_id.into_inner();
    let cache_key = format!("property:{}", id);

    // Try cache first
    if let Ok(Some(cached)) = state.cache.get::<Property>(&cache_key).await {
        log::info!("Cache hit for property {}", id);
        return Ok(HttpResponse::Ok().json(cached));
    }

    // Cache miss
    let property = sqlx::query_as::<_, Property>(
        "SELECT * FROM property_mgmt.properties WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Property not found".to_string()))?;

    // Cache for 1 hour
    state.cache.set(&cache_key, &property, 3600).await.ok();

    Ok(HttpResponse::Ok().json(property))
}

pub async fn update(
    state: web::Data<AppState>,
    property_id: web::Path<Uuid>,
    data: web::Json<UpdateProperty>,
) -> Result<HttpResponse> {
    data.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let id = property_id.into_inner();

    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM property_mgmt.properties WHERE id = $1)"
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    if !exists {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    let mut query = String::from("UPDATE property_mgmt.properties SET updated_at = now()");
    let mut param_count = 1;
    
    if data.name.is_some() {
        param_count += 1;
        query.push_str(&format!(", name = ${}", param_count));
    }
    if data.town.is_some() {
        param_count += 1;
        query.push_str(&format!(", town = ${}", param_count));
    }
    if data.total_rooms.is_some() {
        param_count += 1;
        query.push_str(&format!(", total_rooms = ${}", param_count));
    }
    if data.active_month.is_some() {
        param_count += 1;
        query.push_str(&format!(", active_month = ${}", param_count));
    }
    
    query.push_str(" WHERE id = $1 RETURNING *");

    let mut qry = sqlx::query_as::<_, Property>(&query).bind(id);
    
    if let Some(name) = &data.name {
        qry = qry.bind(name);
    }
    if let Some(town) = &data.town {
        qry = qry.bind(town);
    }
    if let Some(total_rooms) = data.total_rooms {
        qry = qry.bind(total_rooms);
    }
    if let Some(active_month) = data.active_month {
        qry = qry.bind(active_month);
    }

    let property = qry.fetch_one(&state.db).await?;

    // Publish to Kafka
    state.kafka.publish_event(
        "property-events",
        &property.id.to_string(),
        &PropertyEvent::PropertyUpdated { property: property.clone() }
    ).await.ok();

    // Update cache
    let cache_key = format!("property:{}", property.id);
    state.cache.set(&cache_key, &property, 3600).await.ok();
    state.cache.delete("properties:all").await.ok();

    Ok(HttpResponse::Ok().json(property))
}

pub async fn delete(
    state: web::Data<AppState>,
    property_id: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let id = property_id.into_inner();

    let result = sqlx::query("DELETE FROM property_mgmt.properties WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Property not found".to_string()));
    }

    // Publish to Kafka
    state.kafka.publish_event(
        "property-events",
        &id.to_string(),
        &PropertyEvent::PropertyDeleted { property_id: id }
    ).await.ok();

    // Invalidate caches
    let cache_key = format!("property:{}", id);
    state.cache.delete(&cache_key).await.ok();
    state.cache.delete("properties:all").await.ok();
    state.cache.delete_pattern(&format!("water_meters:property:{}*", id)).await.ok();

    Ok(HttpResponse::NoContent().finish())
}