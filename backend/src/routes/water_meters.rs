// src/routes/water_meters.rs

use actix_web::web;
use crate::handlers::water_meter_handler;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/water-meters")
            .route("", web::post().to(water_meter_handler::create))
            .route("", web::get().to(water_meter_handler::list))
            .route("/{id}", web::get().to(water_meter_handler::get))
            .route("/{id}", web::put().to(water_meter_handler::update))
            .route("/{id}", web::delete().to(water_meter_handler::delete))
    );
}