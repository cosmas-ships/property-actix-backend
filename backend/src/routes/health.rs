// src/routes/health.rs

use actix_web::web;
use crate::handlers::health_handler;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health_handler::check));
}