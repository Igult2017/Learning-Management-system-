//! Application Settings

use figment::{
    providers::{Env, Format, Yaml},
    Figment,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main application configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub auth: AuthConfig,
    pub s3: S3Config,
    pub email: EmailConfig,
    pub sms: SmsConfig,
    pub logging: LoggingConfig,
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        let mut cfg: AppConfig = Figment::new()
            .merge(Yaml::file("config.yaml"))
            .merge(Env::prefixed("APP_").split("__"))
            .extract()
            .map_err(|e| anyhow::anyhow!("Failed to load configuration: {e}"))?;

        if let Ok(v) = std::env::var("DATABASE_URL") {
            cfg.database.url = v;
        }
        if let Ok(v) = std::env::var("DB_USE_EMBEDDED") {
            cfg.database.use_embedded = Some(
                v.parse()
                    .map_err(|_| anyhow::anyhow!("invalid DB_USE_EMBEDDED"))?,
            );
        }
        if let Ok(v) = std::env::var("DB_EMBEDDED_DATA_DIR") {
            cfg.database.embedded_data_dir = Some(PathBuf::from(v));
        }
        if let Ok(v) = std::env::var("REDIS_URL") {
            cfg.redis.url = v;
        }
        if let Ok(v) = std::env::var("PORT") {
            cfg.server.port = v.parse().map_err(|_| anyhow::anyhow!("invalid PORT"))?;
        } else if let Ok(v) = std::env::var("SERVER_PORT") {
            cfg.server.port = v
                .parse()
                .map_err(|_| anyhow::anyhow!("invalid SERVER_PORT"))?;
        }
        if let Ok(v) = std::env::var("SERVER_ADDRESS") {
            cfg.server.address = v;
        }
        if let Ok(v) = std::env::var("SERVER_WORKERS") {
            cfg.server.workers = v
                .parse()
                .map_err(|_| anyhow::anyhow!("invalid SERVER_WORKERS"))?;
        }
        if let Ok(v) = std::env::var("SERVER_TIMEOUT_SECONDS") {
            cfg.server.timeout_seconds = v
                .parse()
                .map_err(|_| anyhow::anyhow!("invalid SERVER_TIMEOUT_SECONDS"))?;
        }
        if let Ok(v) = std::env::var("SERVER_BODY_LIMIT_MB") {
            cfg.server.body_limit_mb = v
                .parse()
                .map_err(|_| anyhow::anyhow!("invalid SERVER_BODY_LIMIT_MB"))?;
        }
        if let Ok(v) = std::env::var("S3_ENDPOINT") {
            cfg.s3.endpoint = v;
        }
        if let Ok(v) = std::env::var("S3_REGION") {
            cfg.s3.region = v;
        }
        if let Ok(v) = std::env::var("S3_ACCESS_KEY") {
            cfg.s3.access_key = v;
        }
        if let Ok(v) = std::env::var("S3_SECRET_KEY") {
            cfg.s3.secret_key = v;
        }
        if let Ok(v) = std::env::var("S3_BUCKET") {
            cfg.s3.bucket = v;
        }
        if let Ok(v) = std::env::var("S3_USE_PATH_STYLE") {
            cfg.s3.use_path_style = v
                .parse()
                .map_err(|_| anyhow::anyhow!("invalid S3_USE_PATH_STYLE"))?;
        }

        Ok(cfg)
    }
}

/// Server configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerConfig {
    pub address: String,
    pub port: u16,
    pub workers: usize,
    pub timeout_seconds: u64,
    pub body_limit_mb: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            address: "0.0.0.0".to_string(),
            port: 8000,
            workers: 4,
            timeout_seconds: 30,
            body_limit_mb: 50,
        }
    }
}

/// Database configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout_seconds: u64,
    pub idle_timeout_seconds: u64,
    pub max_lifetime_seconds: u64,
    pub use_embedded: Option<bool>,
    pub embedded_data_dir: Option<PathBuf>,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "postgres://postgres:postgres@localhost:5432/college_lms".to_string(),
            max_connections: 20,
            min_connections: 5,
            acquire_timeout_seconds: 30,
            idle_timeout_seconds: 600,
            max_lifetime_seconds: 1800,
            use_embedded: Some(false),
            embedded_data_dir: None,
        }
    }
}

/// Redis configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RedisConfig {
    pub url: String,
    pub max_connections: u32,
    pub connection_timeout_seconds: u64,
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            url: "redis://localhost:6379".to_string(),
            max_connections: 10,
            connection_timeout_seconds: 5,
        }
    }
}

/// Authentication configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration: i64,
    pub refresh_expiration: i64,
    pub max_failed_attempts: u32,
    pub lockout_duration_minutes: i64,
    pub password_min_length: usize,
    pub require_email_verification: bool,
    pub cookie_secret: String,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "change-me-in-production-use-strong-random-secret".to_string(),
            jwt_expiration: 86400,      // 24 hours
            refresh_expiration: 604800, // 7 days
            max_failed_attempts: 5,
            lockout_duration_minutes: 15,
            password_min_length: 8,
            require_email_verification: true,
            cookie_secret: "change-me-in-production".to_string(),
        }
    }
}

impl AuthConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            jwt_secret: std::env::var("JWT_SECRET").unwrap_or_else(|_| "change-me".into()),
            jwt_expiration: std::env::var("JWT_EXPIRATION")
                .unwrap_or("86400".to_string())
                .parse()?,
            refresh_expiration: std::env::var("REFRESH_EXPIRATION")
                .unwrap_or("604800".to_string())
                .parse()?,
            max_failed_attempts: std::env::var("MAX_FAILED_ATTEMPTS")
                .unwrap_or("5".to_string())
                .parse()?,
            lockout_duration_minutes: std::env::var("LOCKOUT_DURATION_MINUTES")
                .or_else(|_| std::env::var("LOCKOUT_DURATION"))
                .unwrap_or_else(|_| "15".to_string())
                .parse()?,
            password_min_length: std::env::var("PASSWORD_MIN_LENGTH")
                .unwrap_or("8".to_string())
                .parse()?,
            require_email_verification: std::env::var("REQUIRE_EMAIL_VERIFICATION")
                .unwrap_or("true".to_string())
                .parse()?,
            cookie_secret: std::env::var("COOKIE_SECRET").unwrap_or_else(|_| "secret".into()),
        })
    }
}

/// S3/Object Storage configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct S3Config {
    pub endpoint: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
    pub use_path_style: bool,
}

impl Default for S3Config {
    fn default() -> Self {
        Self {
            endpoint: "http://localhost:9000".to_string(),
            region: "us-east-1".to_string(),
            access_key: "minioadmin".to_string(),
            secret_key: "minioadmin".to_string(),
            bucket: "college-lms".to_string(),
            use_path_style: true,
        }
    }
}

/// Email configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EmailConfig {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_user: String,
    pub smtp_pass: String,
    pub from_email: String,
    pub from_name: String,
    pub use_tls: bool,
}

impl Default for EmailConfig {
    fn default() -> Self {
        Self {
            smtp_host: "smtp.example.com".to_string(),
            smtp_port: 587,
            smtp_user: "noreply@college.edu".to_string(),
            smtp_pass: "password".to_string(),
            from_email: "noreply@college.edu".to_string(),
            from_name: "College LMS".to_string(),
            use_tls: true,
        }
    }
}

/// SMS configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SmsConfig {
    pub provider: String,
    pub api_key: String,
    pub api_secret: String,
    pub from_number: String,
}

impl Default for SmsConfig {
    fn default() -> Self {
        Self {
            provider: "twilio".to_string(),
            api_key: "".to_string(),
            api_secret: "".to_string(),
            from_number: "".to_string(),
        }
    }
}

/// Logging configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
    pub output: String,
    pub file_path: Option<PathBuf>,
    pub max_file_size_mb: u64,
    pub max_files: u32,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "json".to_string(),
            output: "stdout".to_string(),
            file_path: None,
            max_file_size_mb: 100,
            max_files: 10,
        }
    }
}
