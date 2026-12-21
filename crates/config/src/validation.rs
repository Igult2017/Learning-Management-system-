//! Configuration Validation

use crate::settings::*;
use anyhow::{Context, Result};

/// Validate application configuration
pub fn validate_config(config: &AppConfig) -> Result<()> {
    validate_server(&config.server)?;
    validate_database(&config.database)?;
    validate_redis(&config.redis)?;
    validate_auth(&config.auth)?;
    validate_s3(&config.s3)?;
    validate_email(&config.email)?;
    Ok(())
}

fn validate_server(config: &ServerConfig) -> Result<()> {
    if config.port == 0 {
        anyhow::bail!("Server port must be > 0");
    }
    if config.workers == 0 {
        anyhow::bail!("Server workers must be > 0");
    }
    if config.timeout_seconds == 0 {
        anyhow::bail!("Server timeout must be > 0");
    }
    Ok(())
}

fn validate_database(config: &DatabaseConfig) -> Result<()> {
    if config.url.is_empty() {
        anyhow::bail!("Database URL is required");
    }
    if config.max_connections == 0 {
        anyhow::bail!("Database max_connections must be > 0");
    }
    if config.max_connections < config.min_connections {
        anyhow::bail!("Database max_connections must be >= min_connections");
    }
    Ok(())
}

fn validate_redis(config: &RedisConfig) -> Result<()> {
    if config.url.is_empty() {
        anyhow::bail!("Redis URL is required");
    }
    if config.max_connections == 0 {
        anyhow::bail!("Redis max_connections must be > 0");
    }
    Ok(())
}

fn validate_auth(config: &AuthConfig) -> Result<()> {
    if config.jwt_secret.len() < 32 {
        anyhow::bail!("JWT secret must be at least 32 characters");
    }
    if config.jwt_expiration <= 0 {
        anyhow::bail!("JWT expiration must be > 0");
    }
    if config.refresh_expiration <= 0 {
        anyhow::bail!("Refresh token expiration must be > 0");
    }
    if config.refresh_expiration <= config.jwt_expiration {
        anyhow::bail!("Refresh token expiration must be > JWT expiration");
    }
    if config.password_min_length < 8 {
        anyhow::bail!("Password minimum length must be >= 8");
    }
    Ok(())
}

fn validate_s3(config: &S3Config) -> Result<()> {
    if config.endpoint.is_empty() {
        anyhow::bail!("S3 endpoint is required");
    }
    if config.bucket.is_empty() {
        anyhow::bail!("S3 bucket is required");
    }
    if config.access_key.is_empty() || config.secret_key.is_empty() {
        anyhow::bail!("S3 credentials are required");
    }
    Ok(())
}

fn validate_email(config: &EmailConfig) -> Result<()> {
    if config.smtp_host.is_empty() {
        anyhow::bail!("SMTP host is required");
    }
    if config.smtp_port == 0 {
        anyhow::bail!("SMTP port must be > 0");
    }
    if config.from_email.is_empty() {
        anyhow::bail!("From email is required");
    }
    Ok(())
}
