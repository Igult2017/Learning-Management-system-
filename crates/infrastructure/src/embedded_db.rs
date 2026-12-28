//! Embedded PostgreSQL (PGlite) support for local development and tests.

use crate::config::DatabaseConfig;
use anyhow::{Context, Result};
use pglite_oxide::extensions::{self, Extension};
use pglite_oxide::PgliteServer;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::OnceCell;
use tracing::info;

pub struct EmbeddedDb {
    server: PgliteServer,
    pool: PgPool,
}

impl EmbeddedDb {
    pub async fn init(config: &DatabaseConfig) -> Result<Arc<Self>> {
        let data_dir = config
            .embedded_data_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from(".pglite/college_lms"));

        let mut builder = PgliteServer::builder().path(data_dir.clone());
        let mut extensions_list: Vec<Extension> = vec![extensions::CITEXT];
        for name in ["uuid-ossp", "pgcrypto"] {
            if let Some(extension) = extensions::by_sql_name(name) {
                extensions_list.push(extension);
            }
        }
        builder = builder.extensions(extensions_list);

        let server = builder.start().context("start embedded Postgres")?;
        let pool = PgPoolOptions::new()
            .max_connections(config.max_connections.min(10))
            .acquire_timeout(std::time::Duration::from_secs(
                config.acquire_timeout_seconds,
            ))
            .connect(&server.database_url())
            .await
            .context("connect to embedded Postgres")?;

        info!(
            "Embedded PostgreSQL (PGlite) started at {}",
            data_dir.display()
        );
        Ok(Arc::new(Self { server, pool }))
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

static EMBEDDED_DB: OnceCell<Arc<EmbeddedDb>> = OnceCell::new();

pub fn should_use_embedded(config: &DatabaseConfig) -> bool {
    config.use_embedded.unwrap_or(false) || config.url.contains("pglite")
}

pub async fn get_embedded_db(config: &DatabaseConfig) -> Result<Arc<EmbeddedDb>> {
    let db = EMBEDDED_DB
        .get_or_try_init(|| EmbeddedDb::init(config))
        .await
        .context("initialize embedded Postgres")?;
    Ok(db.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DatabaseConfig;
    use crate::database::init_pool;

    #[tokio::test]
    async fn embedded_postgres_test() {
        let dir = std::env::temp_dir().join(format!("lms-pglite-test-{}", uuid::Uuid::new_v4()));
        let mut config = DatabaseConfig::default();
        config.url = "pglite://test".to_string();
        config.use_embedded = Some(true);
        config.embedded_data_dir = Some(dir);

        let pool = init_pool(&config).await.expect("embedded database");
        let value: i32 = sqlx::query_scalar("SELECT 1")
            .fetch_one(&pool)
            .await
            .expect("query");
        assert_eq!(value, 1);
    }
}


