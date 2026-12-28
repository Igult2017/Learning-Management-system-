//! Database connection and migration management

use crate::config::DatabaseConfig;
use sqlx::{postgres::PgPoolOptions, PgPool, Postgres, Row, Transaction};
use std::time::Duration;
use tracing::{info, warn};

/// Transaction isolation level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsolationLevel {
    ReadCommitted,
    RepeatableRead,
    Serializable,
}

impl IsolationLevel {
    pub fn as_sql(&self) -> &'static str {
        match self {
            IsolationLevel::ReadCommitted => "READ COMMITTED",
            IsolationLevel::RepeatableRead => "REPEATABLE READ",
            IsolationLevel::Serializable => "SERIALIZABLE",
        }
    }
}

/// Default isolation level for the application
pub const DEFAULT_ISOLATION_LEVEL: IsolationLevel = IsolationLevel::ReadCommitted;

/// Create database connection pool
pub async fn create_pool(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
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

#[cfg(feature = "embedded-db")]
/// Create a database pool, using the embedded PGlite server when configured
pub async fn init_pool(config: &DatabaseConfig) -> anyhow::Result<PgPool> {
    if crate::embedded_db::should_use_embedded(config) {
        let db = crate::embedded_db::get_embedded_db(config).await?;
        let pool = db.pool().clone();
        run_migrations(&pool).await?;
        Ok(pool)
    } else {
        let pool = create_pool(config).await?;
        run_migrations(&pool).await?;
        Ok(pool)
    }
}

#[cfg(not(feature = "embedded-db"))]
/// Create a database pool for the configured external PostgreSQL instance
pub async fn init_pool(config: &DatabaseConfig) -> anyhow::Result<PgPool> {
    let pool = create_pool(config).await?;
    run_migrations(&pool).await?;
    Ok(pool)
}

/// Run database migrations
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    info!("Running database migrations...");
    sqlx::migrate!("./migrations")
        .run(pool)
        .await?;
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
    let stats = sqlx::query("
        SELECT 
            (SELECT count(*) FROM pg_stat_activity WHERE state = 'active') as active_connections,
            (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') as max_connections,
            pg_database_size(current_database()) as database_size_bytes
        ")
    .fetch_one(pool)
    .await?;

    Ok(DatabaseStats {
        active_connections: stats.get::<Option<i64>, _>("active_connections").unwrap_or(0) as u32,
        max_connections: stats.get::<Option<i64>, _>("max_connections").unwrap_or(0) as u32,
        database_size_bytes: stats.get::<Option<i64>, _>("database_size_bytes").unwrap_or(0) as u64,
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
    F: FnOnce(
        &mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, E>> + Send>>,
    E: Into<sqlx::Error>,
{
    let mut tx = pool.begin().await?;
    let result = f(&mut tx).await.map_err(Into::into)?;
    tx.commit().await?;
    Ok(result)
}

/// Transaction helper with isolation level
pub async fn with_transaction_isolated<F, T, E>(
    pool: &PgPool,
    isolation: IsolationLevel,
    mut f: F,
) -> Result<T, sqlx::Error>
where
    F: FnOnce(
        &mut Transaction<'_, Postgres>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, E>> + Send>>,
    E: Into<sqlx::Error>,
{
    let mut tx = pool.begin().await?;
    sqlx::query(&format!(
        "SET TRANSACTION ISOLATION LEVEL {}",
        isolation.as_sql()
    ))
    .execute(&mut *tx)
    .await?;
    let result = f(&mut tx).await.map_err(Into::into)?;
    tx.commit().await?;
    Ok(result)
}

/// Transaction with retry logic for serialization failures
pub async fn with_transaction_retry<F, T>(
    pool: &PgPool,
    isolation: IsolationLevel,
    max_retries: u32,
    mut f: F,
) -> Result<T, sqlx::Error>
where
    F: FnMut(
        &mut Transaction<'_, Postgres>,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<T, sqlx::Error>> + Send>,
    >,
    T: 'static,
{
    let mut retries = 0;
    loop {
        match with_transaction_isolated(pool, isolation, |tx| Box::pin(f(tx))).await {
            Ok(result) => return Ok(result),
            Err(e) => {
                // Check if it's a serialization failure (SQLSTATE 40001)
                if let Some(db_err) = e.as_database_error() {
                    if db_err.code().map(|c| c == "40001").unwrap_or(false) {
                        if retries < max_retries {
                            retries += 1;
                            // Exponential backoff
                            tokio::time::sleep(tokio::time::Duration::from_millis(
                                50 * 2_u64.pow(retries - 1),
                            ))
                            .await;
                            continue;
                        }
                    }
                }
                return Err(e);
            }
        }
    }
}

/// Pagination helper for SQL queries
pub fn build_pagination_query(base_query: &str, pagination: &domain::Pagination) -> String {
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


