//! Health Check Implementation

use application::ports::*;
use crate::cache::RedisCache;
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Instant;
use tracing::{error, info};

/// Health Check Implementation
pub struct HealthCheck {
    pool: PgPool,
    redis: Arc<RedisCache>,
}

impl HealthCheck {
    pub fn new(pool: PgPool, redis: Arc<RedisCache>) -> Self {
        Self { pool, redis }
    }

    pub async fn check(&self) -> HealthStatus {
        let start = Instant::now();
        
        let db_healthy = self.check_database().await;
        let redis_healthy = self.check_redis().await;
        
        let overall_healthy = db_healthy && redis_healthy;
        
        let duration = start.elapsed();
        
        HealthStatus {
            status: if overall_healthy { "healthy" } else { "unhealthy" }.to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            duration_ms: duration.as_millis() as u64,
            checks: vec![
                HealthCheckItem {
                    name: "database".to_string(),
                    status: if db_healthy { "healthy" } else { "unhealthy" }.to_string(),
                    message: if db_healthy { "Database connection OK" } else { "Database connection failed" }.to_string(),
                },
                HealthCheckItem {
                    name: "redis".to_string(),
                    status: if redis_healthy { "healthy" } else { "unhealthy" }.to_string(),
                    message: if redis_healthy { "Redis connection OK" } else { "Redis connection failed" }.to_string(),
                },
            ],
        }
    }

    async fn check_database(&self) -> bool {
        match sqlx::query("SELECT 1").fetch_one(&self.pool).await {
            Ok(_) => {
                debug!("Database health check passed");
                true
            }
            Err(e) => {
                error!("Database health check failed: {}", e);
                false
            }
        }
    }

    async fn check_redis(&self) -> bool {
        match self.redis.health_check().await {
            Ok(true) => {
                debug!("Redis health check passed");
                true
            }
            Ok(false) => {
                error!("Redis health check failed: PONG not received");
                false
            }
            Err(e) => {
                error!("Redis health check failed: {}", e);
                false
            }
        }
    }
}

/// Overall health status
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HealthStatus {
    pub status: String,
    pub timestamp: String,
    pub duration_ms: u64,
    pub checks: Vec<HealthCheckItem>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HealthCheckItem {
    pub name: String,
    pub status: String,
    pub message: String,
}

#[async_trait]
impl HealthCheckTrait for HealthCheck {
    async fn check(&self) -> HealthStatus {
        self.check().await
    }
}

#[async_trait]
pub trait HealthCheckTrait: Send + Sync {
    async fn check(&self) -> HealthStatus;
}