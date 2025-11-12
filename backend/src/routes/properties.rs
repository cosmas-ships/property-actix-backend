// src/routes/properties.rs

use actix_web::web;
use crate::handlers::property_handler;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/properties")
            .route("", web::post().to(property_handler::create))
            .route("", web::get().to(property_handler::list))
            .route("/{id}", web::get().to(property_handler::get))
            .route("/{id}", web::put().to(property_handler::update))
            .route("/{id}", web::delete().to(property_handler::delete))
    );
}