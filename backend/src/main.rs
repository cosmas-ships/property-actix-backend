mod db;
mod handlers;
mod kafka;
mod models;
mod redis;
mod routes;
mod ws; // ✅ Import WebSocket module

use actix::Actor;
use actix_cors::Cors;
use actix_web::{middleware, web, App, HttpServer};
use dotenv::dotenv;
use std::env;
use ws::WsServer; // ✅ Import WebSocket server actor

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Load environment variables
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let kafka_brokers = env::var("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:9092".to_string());
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("PORT must be a valid number");

    // Initialize services
    log::info!("Initializing services...");
    let db_pool = db::create_pool(&database_url).await;
    let cache = redis::client::CacheService::new(&redis_url)
        .await
        .expect("Failed to connect to Redis");
    let kafka_producer = kafka::producer::KafkaProducer::new(&kafka_brokers);

    // ✅ Start WebSocket server actor
    let ws_server = WsServer::new().start();
    let ws_server_addr = ws_server.clone(); // for Kafka broadcast later

    // Create shared app state
    let app_state = web::Data::new(models::AppState {
        db: db_pool.clone(),
        kafka: kafka_producer,
        cache: cache.clone(),
    });

    // --- Start Kafka consumer in background ---
    let consumer_brokers = kafka_brokers.clone();
    let consumer_cache = cache.clone();
    let consumer_ws_server = ws_server_addr.clone(); // ✅ for sending live events to clients

    tokio::spawn(async move {
        log::info!("Starting Kafka consumer...");
        let consumer = kafka::consumer::KafkaConsumer::new(
            &consumer_brokers,
            "property-backend-consumer",
            &["property-events", "water-meter-events"],
        );

        consumer
            .start_consuming(move |key, payload| {
                let cache = consumer_cache.clone();
                let ws_server = consumer_ws_server.clone(); // ✅ send via WebSocket
                async move {
                    log::info!("Processing Kafka message: key={}", key);

                    match serde_json::from_str::<serde_json::Value>(&payload) {
                        Ok(json) => {
                            if let Some(event_type) = json.get("event_type").and_then(|v| v.as_str())
                            {
                                log::info!("Received event type: {}", event_type);

                                // ✅ Broadcast event to all connected WebSocket clients
                                let broadcast_msg = ws::BroadcastMessage(payload.clone());
                                ws_server.do_send(broadcast_msg);

                                // Invalidate related caches
                                match event_type {
                                    "property_created" | "property_updated" => {
                                        if let Err(e) =
                                            cache.delete_pattern("properties:*").await
                                        {
                                            log::error!("Failed to invalidate cache: {}", e);
                                        }
                                    }
                                    "meter_reading" => {
                                        if let Err(e) =
                                            cache.delete_pattern("water_meters:*").await
                                        {
                                            log::error!("Failed to invalidate cache: {}", e);
                                        }
                                    }
                                    _ => log::warn!("Unknown event type: {}", event_type),
                                }
                            }
                        }
                        Err(e) => log::error!("Failed to parse message payload: {}", e),
                    }
                }
            })
            .await;
    });

    // --- Start HTTP + WebSocket server ---
    log::info!("Starting HTTP/WebSocket server at http://{}:{}", host, port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(app_state.clone())
            .app_data(web::Data::new(ws_server.clone())) // ✅ share actor address
            .wrap(middleware::Logger::default())
            .wrap(cors)
            // Normal HTTP routes
            .configure(routes::properties::configure)
            .configure(routes::water_meters::configure)
            .configure(routes::health::configure)
            .configure(routes::cache::configure)
            // ✅ WebSocket route
            .route("/ws", web::get().to(ws::ws_index))
    })
    .bind((host, port))?
    .run()
    .await
}
