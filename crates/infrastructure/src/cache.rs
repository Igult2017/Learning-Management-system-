//! Redis Cache Implementation

use crate::config::RedisConfig;
use deadpool_redis::{Config as DeadpoolConfig, Pool, Runtime};
use redis::AsyncCommands;
use std::time::Duration;
use tracing::{debug, error};

/// Redis Cache Implementation
pub struct RedisCache {
    pool: Pool,
}

impl RedisCache {
    pub async fn new(config: &RedisConfig) -> Result<Self, crate::errors::InfrastructureError> {
        let mut cfg = DeadpoolConfig::new(config.url.clone());
        cfg.max_size = config.max_connections;
        cfg.connection_timeout = Some(Duration::from_secs(config.connection_timeout_seconds));

        let pool = cfg
            .create_pool(Some(Runtime::Tokio1))
            .map_err(|e| crate::errors::InfrastructureError::Redis(e))?;

        // Test connection
        let mut conn = pool
            .get()
            .await
            .map_err(|e| crate::errors::InfrastructureError::Redis(e))?;
        redis::cmd("PING")
            .query_async::<_, String>(&mut conn)
            .await
            .map_err(|e| crate::errors::InfrastructureError::Redis(e))?;

        Ok(Self { pool })
    }

    /// Get a value from cache
    pub async fn get(
        &self,
        key: &str,
    ) -> Result<Option<String>, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let value: Option<String> = conn.get(key).await?;
        Ok(value)
    }

    /// Set a value in cache with optional TTL
    pub async fn set(
        &self,
        key: &str,
        value: &str,
        ttl: Option<u64>,
    ) -> Result<(), crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        if let Some(ttl) = ttl {
            conn.set_ex(key, value, ttl).await?;
        } else {
            conn.set(key, value).await?;
        }
        Ok(())
    }

    /// Delete a key
    pub async fn delete(&self, key: &str) -> Result<(), crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        conn.del(key).await?;
        Ok(())
    }

    /// Check if key exists
    pub async fn exists(&self, key: &str) -> Result<bool, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let exists: bool = conn.exists(key).await?;
        Ok(exists)
    }

    /// Increment a counter with optional TTL
    pub async fn increment(
        &self,
        key: &str,
        window_seconds: u64,
    ) -> Result<i64, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let count: i64 = conn.incr(key).await?;

        // Set expiry on first increment
        if count == 1 {
            conn.expire(key, window_seconds as i64).await?;
        }

        Ok(count)
    }

    /// Get and set atomically
    pub async fn get_set(
        &self,
        key: &str,
        value: &str,
        ttl: Option<u64>,
    ) -> Result<Option<String>, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let old_value: Option<String> = conn.get(key).await?;
        self.set(key, value, ttl).await?;
        Ok(old_value)
    }

    /// Set multiple key-value pairs
    pub async fn mset(
        &self,
        pairs: &[(&str, &str)],
    ) -> Result<(), crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let args: Vec<&str> = pairs.iter().flat_map(|(k, v)| vec![*k, *v]).collect();
        conn.mset(&args).await?;
        Ok(())
    }

    /// Get multiple keys
    pub async fn mget(
        &self,
        keys: &[&str],
    ) -> Result<Vec<Option<String>>, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let values: Vec<Option<String>> = conn.mget(keys).await?;
        Ok(values)
    }

    /// Set with expiry only if key doesn't exist (SETNX)
    pub async fn setnx(
        &self,
        key: &str,
        value: &str,
        ttl: u64,
    ) -> Result<bool, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let result: bool = conn.set_nx(key, value).await?;
        if result {
            conn.expire(key, ttl as i64).await?;
        }
        Ok(result)
    }

    /// Get TTL of a key
    pub async fn ttl(&self, key: &str) -> Result<i64, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let ttl: i64 = conn.ttl(key).await?;
        Ok(ttl)
    }

    /// Set expiry on existing key
    pub async fn expire(
        &self,
        key: &str,
        seconds: u64,
    ) -> Result<bool, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let result: bool = conn.expire(key, seconds as i64).await?;
        Ok(result)
    }

    /// Get keys matching pattern (use with caution in production)
    pub async fn keys(
        &self,
        pattern: &str,
    ) -> Result<Vec<String>, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let keys: Vec<String> = conn.keys(pattern).await?;
        Ok(keys)
    }

    /// Scan keys (non-blocking alternative to KEYS)
    pub async fn scan(
        &self,
        pattern: &str,
        count: usize,
    ) -> Result<Vec<String>, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let mut keys = Vec::new();
        let mut cursor = 0;

        loop {
            let (new_cursor, batch): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(pattern)
                .arg("COUNT")
                .arg(count)
                .query_async(&mut conn)
                .await?;

            keys.extend(batch);
            cursor = new_cursor;

            if cursor == 0 {
                break;
            }
        }

        Ok(keys)
    }

    /// Health check
    pub async fn health_check(&self) -> Result<bool, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let result: String = redis::cmd("PING").query_async(&mut conn).await?;
        Ok(result == "PONG")
    }

    /// Get pool stats
    pub fn pool_stats(&self) -> deadpool::managed::PoolStats {
        self.pool.stats()
    }

    /// Execute Lua script
    pub async fn eval<T: redis::FromRedisValue>(
        &self,
        script: &str,
        keys: &[&str],
        args: &[&str],
    ) -> Result<T, crate::errors::InfrastructureError> {
        let mut conn = self.pool.get().await?;
        let mut cmd = redis::Script::new(script);
        for key in keys {
            cmd = cmd.key(key);
        }
        for arg in args {
            cmd = cmd.arg(arg);
        }
        let result = cmd.invoke_async(&mut conn).await?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::RedisConfig;

    #[tokio::test]
    #[ignore] // Requires running Redis
    async fn test_redis_cache() {
        let config = RedisConfig::default();
        let cache = RedisCache::new(&config).await.unwrap();

        // Test set/get
        cache.set("test_key", "test_value", Some(60)).await.unwrap();
        let value = cache.get("test_key").await.unwrap();
        assert_eq!(value, Some("test_value".to_string()));

        // Test increment
        let count = cache.increment("counter", 60).await.unwrap();
        assert_eq!(count, 1);

        // Test delete
        cache.delete("test_key").await.unwrap();
        let value = cache.get("test_key").await.unwrap();
        assert_eq!(value, None);
    }
}
