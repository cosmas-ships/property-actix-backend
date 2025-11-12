// src/routes/cache.rs

use actix_web::web;
use crate::handlers::cache_handler;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/cache")
            .route("/clear/{pattern}", web::delete().to(cache_handler::clear_pattern))
            .route("/clear-all", web::delete().to(cache_handler::clear_all))
    );
}