//! Embedded PostgreSQL using pglite-oxide
//! Provides a lightweight embedded PostgreSQL for development/testing without external dependencies

use crate::config::DatabaseConfig;
use pglite_oxide::{PGlite, Config as PGliteConfig};
use sqlx::{PgPool, Row};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::OnceCell;
use tracing::{info, warn};

/// Embedded PostgreSQL instance
pub struct EmbeddedDb {
    pglite: Arc<PGlite>,
    pool: PgPool,
    data_dir: PathBuf,
}

static EMBEDDED_DB: OnceCell<EmbeddedDb> = OnceCell::const_new();

impl EmbeddedDb {
    /// Initialize embedded PostgreSQL
    pub async fn init(config: &DatabaseConfig) -> Result<Arc<Self>, crate::errors::InfrastructureError> {
        let data_dir = PathBuf::from(&config.embedded_data_dir)
            .unwrap_or_else(|| std::env::temp_dir().join("college-lms-pglite"));
        
        std::fs::create_dir_all(&data_dir).map_err(|e| {
            crate::errors::InfrastructureError::Io(e)
        })?;

        info!("Initializing embedded PostgreSQL at: {}", data_dir.display());

        // Configure PGlite
        let pglite_config = PGliteConfig::new(data_dir.clone())
            .with_extensions(&["uuid-ossp", "pgcrypto", "citext"]);

        let pglite = PGlite::new(pglite_config).await.map_err(|e| {
            crate::errors::InfrastructureError::EmbeddedDb(e.to_string())
        })?;

        let pglite = Arc::new(pglite);

        // Get connection string from PGlite
        let conn_str = pglite.connection_string().await.map_err(|e| {
            crate::errors::InfrastructureError::EmbeddedDb(e.to_string())
        })?;

        info!("Embedded PostgreSQL connection: {}", conn_str);

        // Create SQLx pool
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(&conn_str)
            .await
            .map_err(|e| crate::errors::InfrastructureError::Database(e))?;

        // Run migrations
        sqlx::migrate!("./crates/infrastructure/migrations")
            .run(&pool)
            .await
            .map_err(|e| crate::errors::InfrastructureError::Migration(e))?;

        let embedded = Arc::new(Self {
            pglite,
            pool,
            data_dir,
        });

        info!("Embedded PostgreSQL initialized successfully");
        Ok(embedded)
    }

    /// Get the SQLx pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Get the PGlite instance
    pub fn pglite(&self) -> &Arc<PGlite> {
        &self.pglite
    }

    /// Shutdown embedded database
    pub async fn shutdown(&self) -> Result<(), crate::errors::InfrastructureError> {
        info!("Shutting down embedded PostgreSQL");
        self.pool.close().await;
        self.pglite.shutdown().await.map_err(|e| {
            crate::errors::InfrastructureError::EmbeddedDb(e.to_string())
        })?;
        info!("Embedded PostgreSQL shutdown complete");
        Ok(())
    }
}

/// Get or initialize the global embedded database
pub async fn get_embedded_db(config: &DatabaseConfig) -> Result<Arc<EmbeddedDb>, crate::errors::InfrastructureError> {
    EMBEDDED_DB
        .get_or_try_init(|| async { EmbeddedDb::init(config).await })
        .await
        .cloned()
}

/// Check if embedded database should be used
pub fn should_use_embedded(config: &DatabaseConfig) -> bool {
    config.use_embedded.unwrap_or(false) || config.url.contains("pglite")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DatabaseConfig;

    #[tokio::test]
    async fn test_embedded_db() {
        let config = DatabaseConfig {
            url: "pglite://test".to_string(),
            use_embedded: Some(true),
            embedded_data_dir: None,
            max_connections: 5,
            min_connections: 1,
            acquire_timeout_seconds: 30,
            idle_timeout_seconds: 600,
            max_lifetime_seconds: 1800,
        };

        let db = EmbeddedDb::init(&config).await.unwrap();
        let result = sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(result, 1);
        db.shutdown().await.unwrap();
    }
}