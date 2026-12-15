//! Authentication Infrastructure Implementations

use application::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{DateTime, Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use infrastructure::cache::RedisCache;
use rand::Rng;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// JWT Claims
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: String,        // User ID
    pub email: String,
    pub role: UserRole,
    pub exp: i64,           // Expiration timestamp
    pub iat: i64,           // Issued at timestamp
    pub jti: String,        // JWT ID
}

/// Auth configuration
#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration: i64,        // Seconds
    pub refresh_expiration: i64,    // Seconds
    pub max_failed_attempts: u32,
    pub lockout_duration_minutes: i64,
    pub password_min_length: usize,
    pub require_email_verification: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "change-me-in-production-use-strong-random-secret".to_string(),
            jwt_expiration: 86400,        // 24 hours
            refresh_expiration: 604800,   // 7 days
            max_failed_attempts: 5,
            lockout_duration_minutes: 15,
            password_min_length: 8,
            require_email_verification: true,
        }
    }
}

impl AuthConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            jwt_secret: std::env::var("JWT_SECRET").unwrap_or_else(|_| "change-me-in-production-use-strong-random-secret".into()),
            jwt_expiration: std::env::var("JWT_EXPIRATION").unwrap_or("86400").parse()?,
            refresh_expiration: std::env::var("REFRESH_EXPIRATION").unwrap_or("604800").parse()?,
            max_failed_attempts: std::env::var("MAX_FAILED_ATTEMPTS").unwrap_or("5").parse()?,
            lockout_duration_minutes: std::env::var("LOCKOUT_DURATION").unwrap_or("15").parse()?,
            password_min_length: std::env::var("PASSWORD_MIN_LENGTH").unwrap_or("8").parse()?,
            require_email_verification: std::env::var("REQUIRE_EMAIL_VERIFICATION").unwrap_or("true").parse()?,
        })
    }
}

/// JWT Token Service
pub struct JwtService {
    config: AuthConfig,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtService {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(config.jwt_secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            config,
        }
    }

    pub fn generate_access_token(&self, user: &User) -> DomainResult<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.config.jwt_expiration);
        let jti = Uuid::new_v4().to_string();

        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email.to_string(),
            role: user.role,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| DomainError::Internal(format!("Failed to generate token: {}", e)))
    }

    pub fn generate_refresh_token(&self, user_id: EntityId) -> DomainResult<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.config.refresh_expiration);
        let jti = Uuid::new_v4().to_string();

        let claims = Claims {
            sub: user_id.to_string(),
            email: String::new(),
            role: UserRole::Student,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| DomainError::Internal(format!("Failed to generate refresh token: {}", e)))
    }

    pub fn validate_token(&self, token: &str) -> DomainResult<Claims> {
        let mut validation = Validation::default();
        validation.validate_exp = true;
        
        let token_data: TokenData<Claims> = decode(token, &self.decoding_key, &validation)
            .map_err(|e| DomainError::TokenInvalid)?;
        
        Ok(token_data.claims)
    }
}

#[async_trait]
impl JwtServiceTrait for JwtService {
    async fn generate_access_token(&self, user: &User) -> DomainResult<String> {
        self.generate_access_token(user)
    }

    async fn generate_refresh_token(&self, user_id: EntityId) -> DomainResult<String> {
        self.generate_refresh_token(user_id)
    }

    async fn validate_token(&self, token: &str) -> DomainResult<Claims> {
        self.validate_token(token)
    }
}

/// Trait for JWT service to allow mocking
#[async_trait]
pub trait JwtServiceTrait: Send + Sync {
    async fn generate_access_token(&self, user: &User) -> DomainResult<String>;
    async fn generate_refresh_token(&self, user_id: EntityId) -> DomainResult<String>;
    async fn validate_token(&self, token: &str) -> DomainResult<Claims>;
}

/// Password hashing service
pub struct PasswordService;

impl PasswordService {
    pub fn hash_password(password: &str) -> DomainResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| DomainError::Internal(format!("Failed to hash password: {}", e)))?;
        Ok(password_hash.to_string())
    }

    pub fn verify_password(password: &str, hash: &str) -> DomainResult<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| DomainError::Internal(format!("Invalid hash format: {}", e)))?;
        let argon2 = Argon2::default();
        Ok(argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }

    pub fn validate_strength(password: &str, min_length: usize) -> DomainResult<()> {
        if password.len() < min_length {
            return Err(DomainError::Validation(format!(
                "Password must be at least {} characters", min_length
            )));
        }
        Ok(())
    }
}

/// Password Service Trait
#[async_trait]
pub trait PasswordServiceTrait: Send + Sync {
    async fn hash_password(&self, password: &str) -> DomainResult<String>;
    async fn verify_password(&self, password: &str, hash: &str) -> DomainResult<bool>;
    async fn validate_strength(&self, password: &str, min_length: usize) -> DomainResult<()>;

    fn hash_password_sync(&self, password: &str) -> DomainResult<String> {
        PasswordService::hash_password(password)
    }

    fn verify_password_sync(&self, password: &str, hash: &str) -> DomainResult<bool> {
        PasswordService::verify_password(password, hash)
    }

    fn validate_strength_sync(&self, password: &str, min_length: usize) -> DomainResult<()> {
        PasswordService::validate_strength(password, min_length)
    }
}

impl PasswordServiceTrait for PasswordService {
    async fn hash_password(&self, password: &str) -> DomainResult<String> {
        Self::hash_password(password)
    }

    async fn verify_password(&self, password: &str, hash: &str) -> DomainResult<bool> {
        Self::verify_password(password, hash)
    }

    async fn validate_strength(&self, password: &str, min_length: usize) -> DomainResult<()> {
        Self::validate_strength(password, min_length)
    }
}

/// Token Store using Redis
pub struct TokenStoreImpl {
    redis: Arc<RedisCache>,
}

impl TokenStoreImpl {
    pub fn new(redis: Arc<RedisCache>) -> Self {
        Self { redis }
    }
}

#[async_trait]
impl TokenStore for TokenStoreImpl {
    async fn store_refresh_token(&self, user_id: EntityId, token: String, expires_at: DateTime<Utc>) -> DomainResult<()> {
        let key = format!("refresh_token:{}", token);
        let ttl = (expires_at - Utc::now()).num_seconds() as u64;
        self.redis.set(&key, &user_id.to_string(), Some(ttl)).await
    }

    async fn validate_refresh_token(&self, token: &str) -> DomainResult<EntityId> {
        let key = format!("refresh_token:{}", token);
        let user_id_str = self.redis.get(&key).await?
            .ok_or(DomainError::TokenInvalid)?;
        EntityId::parse(&user_id_str)
    }

    async fn revoke_refresh_token(&self, token: &str) -> DomainResult<()> {
        let key = format!("refresh_token:{}", token);
        self.redis.delete(&key).await
    }

    async fn revoke_all_user_tokens(&self, user_id: EntityId) -> DomainResult<()> {
        // This would require a more complex implementation with user->token mapping
        // For now, we'll just return Ok
        Ok(())
    }
}

/// Password Reset Token Store
pub struct PasswordResetStoreImpl {
    redis: Arc<RedisCache>,
}

impl PasswordResetStoreImpl {
    pub fn new(redis: Arc<RedisCache>) -> Self {
        Self { redis }
    }
}

#[async_trait]
impl PasswordResetStore for PasswordResetStoreImpl {
    async fn store_token(&self, user_id: EntityId, token: String, expires_at: DateTime<Utc>) -> DomainResult<()> {
        let key = format!("password_reset:{}", token);
        let ttl = (expires_at - Utc::now()).num_seconds() as u64;
        self.redis.set(&key, &user_id.to_string(), Some(ttl)).await
    }

    async fn validate_token(&self, token: &str) -> DomainResult<EntityId> {
        let key = format!("password_reset:{}", token);
        let user_id_str = self.redis.get(&key).await?
            .ok_or(DomainError::TokenInvalid)?;
        EntityId::parse(&user_id_str)
    }

    async fn consume_token(&self, token: &str) -> DomainResult<()> {
        let key = format!("password_reset:{}", token);
        self.redis.delete(&key).await
    }
}

/// Email Verification Store
pub struct EmailVerificationStoreImpl {
    redis: Arc<RedisCache>,
}

impl EmailVerificationStoreImpl {
    pub fn new(redis: Arc<RedisCache>) -> Self {
        Self { redis }
    }
}

#[async_trait]
impl EmailVerificationStore for EmailVerificationStoreImpl {
    async fn store_token(&self, user_id: EntityId, token: String, expires_at: DateTime<Utc>) -> DomainResult<()> {
        let key = format!("email_verify:{}", token);
        let ttl = (expires_at - Utc::now()).num_seconds() as u64;
        self.redis.set(&key, &user_id.to_string(), Some(ttl)).await
    }

    async fn validate_token(&self, token: &str) -> DomainResult<EntityId> {
        let key = format!("email_verify:{}", token);
        let user_id_str = self.redis.get(&key).await?
            .ok_or(DomainError::TokenInvalid)?;
        EntityId::parse(&user_id_str)
    }

    async fn consume_token(&self, token: &str) -> DomainResult<()> {
        let key = format!("email_verify:{}", token);
        self.redis.delete(&key).await
    }
}

/// Rate Limiter using Redis
pub struct RateLimiterImpl {
    redis: Arc<RedisCache>,
}

impl RateLimiterImpl {
    pub fn new(redis: Arc<RedisCache>) -> Self {
        Self { redis }
    }
}

#[async_trait]
impl RateLimiter for RateLimiterImpl {
    async fn check_rate_limit(&self, key: &str, limit: u32, window_seconds: u64) -> DomainResult<bool> {
        let current = self.redis.increment(key, window_seconds).await?;
        Ok(current <= limit as i64)
    }

    async fn increment(&self, key: &str, window_seconds: u64) -> DomainResult<u32> {
        self.redis.increment(key, window_seconds).await
    }

    async fn reset(&self, key: &str) -> DomainResult<()> {
        self.redis.delete(key).await
    }
}