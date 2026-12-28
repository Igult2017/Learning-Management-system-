//! Infrastructure errors

use thiserror::Error;

use domain::errors::DomainError;

/// Infrastructure layer errors
#[derive(Error, Debug)]
pub enum InfrastructureError {
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
    #[error("Storage error: {0}")]
    Storage(String),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("SMS error: {0}")]
    Sms(String),
    #[error("Email error: {0}")]
    Email(String),
}

impl From<DomainError> for InfrastructureError {
    fn from(err: DomainError) -> Self {
        InfrastructureError::Internal(err.to_string())
    }
}

pub type InfrastructureResult<T> = Result<T, InfrastructureError>;


