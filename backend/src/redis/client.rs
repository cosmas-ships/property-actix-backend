// src/redis/client.rs
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use crate::models::{AppError, Result};

#[derive(Clone)]
pub struct CacheService {
    client: ConnectionManager,
}

impl CacheService {
    /// Create a new CacheService and connect to Redis
    pub async fn new(redis_url: &str) -> Result<Self> {
        log::info!("Connecting to Redis at {}...", redis_url);
        let client = redis::Client::open(redis_url)?;
        let manager = ConnectionManager::new(client).await?;
        Ok(Self { client: manager })
    }

    /// Get a value from Redis and deserialize it
    pub async fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<Option<T>> {
        let mut conn = self.client.clone();
        let value: Option<String> = redis::cmd("GET")
            .arg(key)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Cache(format!("Redis GET failed: {}", e)))?;

        match value {
            Some(v) => {
                let data = serde_json::from_str(&v)
                    .map_err(|e| AppError::Cache(format!("Failed to deserialize: {}", e)))?;
                Ok(Some(data))
            }
            None => Ok(None),
        }
    }

    /// Set a value in Redis with a TTL
    pub async fn set<T: Serialize>(&self, key: &str, value: &T, ttl_seconds: usize) -> Result<()> {
        let mut conn = self.client.clone();
        let serialized = serde_json::to_string(value)
            .map_err(|e| AppError::Cache(format!("Failed to serialize: {}", e)))?;

        let _: () = redis::cmd("SETEX")
            .arg(key)
            .arg(ttl_seconds)
            .arg(serialized)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Cache(format!("Redis SETEX failed: {}", e)))?;

        Ok(())
    }

    /// Delete a single key from Redis
    pub async fn delete(&self, key: &str) -> Result<()> {
        let mut conn = self.client.clone();
        let _: () = redis::cmd("DEL")
            .arg(key)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Cache(format!("Redis DEL failed: {}", e)))?;

        Ok(())
    }

    /// Delete multiple keys matching a pattern
    pub async fn delete_pattern(&self, pattern: &str) -> Result<()> {
        let mut conn = self.client.clone();

        // Get all keys matching the pattern
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Cache(format!("Redis KEYS failed: {}", e)))?;

        if !keys.is_empty() {
            // Delete all matching keys
            let _: () = redis::cmd("DEL")
                .arg(&keys)
                .query_async(&mut conn)
                .await
                .map_err(|e| AppError::Cache(format!("Redis DEL failed: {}", e)))?;
        }

        Ok(())
    }
}
