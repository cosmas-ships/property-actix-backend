// src/kafka/consumer.rs

use rdkafka::config::ClientConfig;
use rdkafka::consumer::{StreamConsumer, Consumer};
use rdkafka::Message;
use futures::StreamExt;
use tokio::time::{sleep, Duration};
use log::{info, error};

/// KafkaConsumer wraps a StreamConsumer and provides async message processing with automatic retries
pub struct KafkaConsumer {
    brokers: String,
    group_id: String,
    topics: Vec<String>,
}

impl KafkaConsumer {
    /// Create a new KafkaConsumer configuration (does not connect yet)
    pub fn new(brokers: &str, group_id: &str, topics: &[&str]) -> Self {
        Self {
            brokers: brokers.to_string(),
            group_id: group_id.to_string(),
            topics: topics.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// Start consuming messages asynchronously with an async handler
    /// Automatically reconnects on errors with exponential backoff
    pub async fn start_consuming<F, Fut>(&self, mut handler: F)
    where
        F: FnMut(String, String) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = ()> + Send,
    {
        let mut retry_seconds = 1;

        loop {
            match self.create_consumer().await {
                Ok(consumer) => {
                    info!("Kafka consumer connected successfully");
                    retry_seconds = 1; // reset retry counter on success

                    let mut stream = consumer.stream();

                    while let Some(message) = stream.next().await {
                        match message {
                            Ok(msg) => {
                                if let (Some(key), Some(payload)) = (msg.key(), msg.payload()) {
                                    let key_str = String::from_utf8_lossy(key).to_string();
                                    let payload_str = String::from_utf8_lossy(payload).to_string();
                                    info!("Received message: topic={}, key={}", msg.topic(), key_str);

                                    // Call the async handler
                                    handler(key_str, payload_str).await;
                                }
                            }
                            Err(e) => {
                                error!("Kafka error: {}", e);
                                break; // exit inner loop to reconnect
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to create Kafka consumer: {}", e);
                }
            }

            // Exponential backoff before retrying
            info!("Retrying Kafka connection in {} seconds...", retry_seconds);
            sleep(Duration::from_secs(retry_seconds)).await;
            retry_seconds = (retry_seconds * 2).min(60); // cap backoff at 60s
        }
    }

    /// Internal function to create a StreamConsumer and subscribe to topics
    async fn create_consumer(&self) -> Result<StreamConsumer, rdkafka::error::KafkaError> {
        let consumer: StreamConsumer = ClientConfig::new()
            .set("bootstrap.servers", &self.brokers)
            .set("group.id", &self.group_id)
            .set("enable.auto.commit", "true")
            .set("auto.offset.reset", "earliest")
            .create()?;

        consumer
            .subscribe(&self.topics.iter().map(|s| s.as_str()).collect::<Vec<_>>())?;

        Ok(consumer)
    }
}
