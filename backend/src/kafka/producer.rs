// src/kafka/producer.rs

use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use serde::Serialize;
use std::time::Duration;
use crate::models::AppError;

#[derive(Clone)]
pub struct KafkaProducer {
    producer: FutureProducer,
}

impl KafkaProducer {
    pub fn new(brokers: &str) -> Self {
        log::info!("Initializing Kafka producer with brokers: {}", brokers);
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "5000")
            .set("compression.type", "snappy")
            .create()
            .expect("Failed to create Kafka producer");

        Self { producer }
    }

    pub async fn publish_event<T: Serialize>(
        &self,
        topic: &str,
        key: &str,
        event: &T,
    ) -> Result<(), AppError> {
        let payload = serde_json::to_string(event)
            .map_err(|e| AppError::Kafka(format!("Failed to serialize event: {}", e)))?;

        let record = FutureRecord::to(topic)
            .key(key)
            .payload(&payload);

        self.producer
            .send(record, Duration::from_secs(0))
            .await
            .map_err(|(e, _)| AppError::Kafka(format!("Failed to publish event: {}", e)))?;

        log::info!("Published event to topic '{}' with key '{}'", topic, key);
        Ok(())
    }
}