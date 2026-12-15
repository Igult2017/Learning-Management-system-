//! Database connection and migration management

use crate::config::DatabaseConfig;
use crate::embedded_db::{get_embedded_db, should_use_embedded, EmbeddedDb};
use sqlx::{postgres::PgPoolOptions, PgPool, Row};
use std::time::Duration;
use tracing::{info, warn};

/// Create database connection pool (uses embedded PGlite if configured)
pub async fn create_pool(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
    // Check if we should use embedded database
    if should_use_embedded(config) {
        info!("Using embedded PostgreSQL (pglite-oxide)");
        let embedded = get_embedded_db(config).await.map_err(|e| {
            sqlx::Error::Configuration(Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to initialize embedded database: {}", e)
            )))
        })?;
        return Ok(embedded.pool().clone());
    }

    // Regular PostgreSQL connection
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(Duration::from_secs(config.acquire_timeout_seconds))
        .idle_timeout(Duration::from_secs(config.idle_timeout_seconds))
        .max_lifetime(Duration::from_secs(config.max_lifetime_seconds))
        .connect(&config.url)
        .await?;

    info!("Database connection pool created successfully");
    Ok(pool)
}

/// Run database migrations
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    info!("Running database migrations...");
    sqlx::migrate!("./crates/infrastructure/migrations").run(pool).await?;
    info!("Database migrations completed successfully");
    Ok(())
}

/// Check database health
pub async fn check_health(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").fetch_one(pool).await?;
    Ok(())
}

/// Get database statistics
pub async fn get_stats(pool: &PgPool) -> Result<DatabaseStats, sqlx::Error> {
    let stats = sqlx::query!(
        r#"
        SELECT 
            (SELECT count(*) FROM pg_stat_activity WHERE state = 'active') as active_connections,
            (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') as max_connections,
            pg_database_size(current_database()) as database_size_bytes
        "#
    )
    .fetch_one(pool)
    .await?;

    Ok(DatabaseStats {
        active_connections: stats.active_connections.unwrap_or(0) as u32,
        max_connections: stats.max_connections.unwrap_or(0) as u32,
        database_size_bytes: stats.database_size_bytes.unwrap_or(0) as u64,
    })
}

/// Database statistics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DatabaseStats {
    pub active_connections: u32,
    pub max_connections: u32,
    pub database_size_bytes: u64,
}

/// Transaction helper
pub async fn with_transaction<F, T, E>(pool: &PgPool, f: F) -> Result<T, sqlx::Error>
where
    F: FnOnce(&mut sqlx::Transaction<'_, sqlx::Postgres>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, E>> + Send>>,
    E: Into<sqlx::Error>,
{
    let mut tx = pool.begin().await?;
    let result = f(&mut tx).await.map_err(Into::into)?;
    tx.commit().await?;
    Ok(result)
}

/// Pagination helper for SQL queries
pub fn build_pagination_query(base_query: &str, pagination: &crate::Pagination) -> String {
    let offset = pagination.offset();
    let limit = pagination.limit();
    format!("{} LIMIT {} OFFSET {}", base_query, limit, offset)
}

/// Build WHERE clause from filters
pub fn build_where_clause(filters: &HashMap<String, String>) -> (String, Vec<String>) {
    let mut conditions = Vec::new();
    let mut params = Vec::new();
    let mut param_index = 1;

    for (key, value) in filters {
        if !value.is_empty() {
            conditions.push(format!("{} = ${}", key, param_index));
            params.push(value.clone());
            param_index += 1;
        }
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    (where_clause, params)
}

use std::collections::HashMap;