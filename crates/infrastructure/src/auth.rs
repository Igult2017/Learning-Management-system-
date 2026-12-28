//! Authentication Infrastructure Implementations

use application::ports::*;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use crate::cache::RedisCache;
pub use application::ports::{
    EmailVerificationStore, PasswordResetStore, RateLimiter, TokenStore,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use rand::Rng;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

/// JWT Claims
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: String, // User ID
    pub email: String,
    pub role: UserRole,
    pub exp: i64,    // Expiration timestamp
    pub iat: i64,    // Issued at timestamp
    pub jti: String, // JWT ID
}

/// Auth configuration
#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration: i64,     // Seconds
    pub refresh_expiration: i64, // Seconds
    pub max_failed_attempts: u32,
    pub lockout_duration_minutes: i64,
    pub password_min_length: usize,
    pub require_email_verification: bool,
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
        }
    }
}

impl AuthConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "change-me-in-production-use-strong-random-secret".into()),
            jwt_expiration: std::env::var("JWT_EXPIRATION").unwrap_or("86400".to_string()).parse()?,
            refresh_expiration: std::env::var("REFRESH_EXPIRATION")
                .unwrap_or("604800".to_string())
                .parse()?,
            max_failed_attempts: std::env::var("MAX_FAILED_ATTEMPTS")
                .unwrap_or("5".to_string())
                .parse()?,
            lockout_duration_minutes: std::env::var("LOCKOUT_DURATION").unwrap_or("15".to_string()).parse()?,
            password_min_length: std::env::var("PASSWORD_MIN_LENGTH")
                .unwrap_or("8".to_string())
                .parse()?,
            require_email_verification: std::env::var("REQUIRE_EMAIL_VERIFICATION")
                .unwrap_or("true".to_string())
                .parse()?,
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
                "Password must be at least {} characters",
                min_length
            )));
        }
        Ok(())
    }
}

/// Password Service Trait
pub trait PasswordServiceTrait: Send + Sync {
    fn hash_password(&self, password: &str) -> DomainResult<String>;
    fn verify_password(&self, password: &str, hash: &str) -> DomainResult<bool>;
    fn validate_strength(&self, password: &str, min_length: usize) -> DomainResult<()>;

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
    fn hash_password(&self, password: &str) -> DomainResult<String> {
        Self::hash_password(password)
    }

    fn verify_password(&self, password: &str, hash: &str) -> DomainResult<bool> {
        Self::verify_password(password, hash)
    }

    fn validate_strength(&self, password: &str, min_length: usize) -> DomainResult<()> {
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
    async fn store_refresh_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> DomainResult<()> {
        let key = format!("refresh_token:{}", token);
        let ttl = (expires_at - Utc::now()).num_seconds() as u64;
        self.redis.set(&key, &user_id.to_string(), Some(ttl)).await.map_err(|e| DomainError::Internal(e.to_string()))
    }

    async fn validate_refresh_token(&self, token: &str) -> DomainResult<EntityId> {
        let key = format!("refresh_token:{}", token);
        let user_id_str = self
            .redis
            .get(&key)
            .await.map_err(|e| DomainError::Internal(e.to_string()))?
            .ok_or(DomainError::TokenInvalid)?;
        EntityId::parse(&user_id_str)
    }

    async fn revoke_refresh_token(&self, token: &str) -> DomainResult<()> {
        let key = format!("refresh_token:{}", token);
        self.redis.delete(&key).await.map_err(|e| DomainError::Internal(e.to_string()))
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
    async fn store_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> DomainResult<()> {
        let key = format!("password_reset:{}", token);
        let ttl = (expires_at - Utc::now()).num_seconds() as u64;
        self.redis.set(&key, &user_id.to_string(), Some(ttl)).await.map_err(|e| DomainError::Internal(e.to_string()))
    }

    async fn validate_token(&self, token: &str) -> DomainResult<EntityId> {
        let key = format!("password_reset:{}", token);
        let user_id_str = self
            .redis
            .get(&key)
            .await.map_err(|e| DomainError::Internal(e.to_string()))?
            .ok_or(DomainError::TokenInvalid)?;
        EntityId::parse(&user_id_str)
    }

    async fn consume_token(&self, token: &str) -> DomainResult<()> {
        let key = format!("password_reset:{}", token);
        self.redis.delete(&key).await.map_err(|e| DomainError::Internal(e.to_string()))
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
    async fn store_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> DomainResult<()> {
        let key = format!("email_verify:{}", token);
        let ttl = (expires_at - Utc::now()).num_seconds() as u64;
        self.redis.set(&key, &user_id.to_string(), Some(ttl)).await.map_err(|e| DomainError::Internal(e.to_string()))
    }

    async fn validate_token(&self, token: &str) -> DomainResult<EntityId> {
        let key = format!("email_verify:{}", token);
        let user_id_str = self
            .redis
            .get(&key)
            .await.map_err(|e| DomainError::Internal(e.to_string()))?
            .ok_or(DomainError::TokenInvalid)?;
        EntityId::parse(&user_id_str)
    }

    async fn consume_token(&self, token: &str) -> DomainResult<()> {
        let key = format!("email_verify:{}", token);
        self.redis.delete(&key).await.map_err(|e| DomainError::Internal(e.to_string()))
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
    async fn check_rate_limit(
        &self,
        key: &str,
        limit: u32,
        window_seconds: u64,
    ) -> DomainResult<bool> {
        let current = self.redis.increment(key, window_seconds).await.map_err(|e| DomainError::Internal(e.to_string()))? as u32;
        Ok(i64::from(current) <= limit as i64)
    }

    async fn increment(&self, key: &str, window_seconds: u64) -> DomainResult<u32> {
        Ok(self.redis.increment(key, window_seconds).await.map_err(|e| DomainError::Internal(e.to_string()))? as u32)
    }

    async fn reset(&self, key: &str) -> DomainResult<()> {
        self.redis.delete(key).await.map_err(|e| DomainError::Internal(e.to_string()))
    }
}

/// Distributed Lock Service
pub struct DistributedLockService {
    redis: Arc<RedisCache>,
}

impl DistributedLockService {
    pub fn new(redis: Arc<RedisCache>) -> Self {
        Self { redis }
    }

    /// Try to acquire a lock with TTL
    /// Returns true if lock acquired, false if already held
    pub async fn try_lock(&self, key: &str, ttl_seconds: u64, owner: &str) -> DomainResult<bool> {
        let lock_key = format!("lock:{}", key);
        let result = self
            .redis
            .setnx(&lock_key, owner, ttl_seconds)
            .await.map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(result)
    }

    /// Release a lock only if we own it
    pub async fn release_lock(&self, key: &str, owner: &str) -> DomainResult<bool> {
        let lock_key = format!("lock:{}", key);
        // Use Lua script for atomic check-and-delete
        let script = r#"
            if redis.call("get", KEYS[1]) == ARGV[1] then
                return redis.call("del", KEYS[1])
            else
                return 0
            end
        "#;
        let result: i64 = self.redis.eval(script, &[&lock_key], &[owner]).await.map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(result == 1)
    }

    /// Extend lock TTL if we own it
    pub async fn extend_lock(
        &self,
        key: &str,
        ttl_seconds: u64,
        owner: &str,
    ) -> DomainResult<bool> {
        let lock_key = format!("lock:{}", key);
        let script = r#"
            if redis.call("get", KEYS[1]) == ARGV[1] then
                return redis.call("expire", KEYS[1], ARGV[2])
            else
                return 0
            end
        "#;
        let result: i64 = self
            .redis
            .eval(script, &[&lock_key], &[owner, &ttl_seconds.to_string()])
            .await.map_err(|e| DomainError::Internal(e.to_string()))?;
        Ok(result == 1)
    }

    /// Check if lock exists and who owns it
    pub async fn get_lock_owner(&self, key: &str) -> DomainResult<Option<String>> {
        let lock_key = format!("lock:{}", key);
        Ok(self.redis.get(&lock_key).await.map_err(|e| DomainError::Internal(e.to_string()))?)
    }
}

/// Extension Lock Service - specialized for deadline extensions
pub struct ExtensionLockService {
    lock_service: Arc<DistributedLockService>,
}

impl ExtensionLockService {
    pub fn new(redis: Arc<RedisCache>) -> Self {
        Self {
            lock_service: Arc::new(DistributedLockService::new(redis)),
        }
    }

    /// Try to acquire lock for extension approval
    pub async fn try_acquire_approval_lock(
        &self,
        extension_id: &str,
        approver_id: &str,
    ) -> DomainResult<bool> {
        self.lock_service
            .try_lock(
                &format!("extension:approval:{}", extension_id),
                300,
                approver_id,
            )
            .await
    }

    /// Release approval lock
    pub async fn release_approval_lock(
        &self,
        extension_id: &str,
        approver_id: &str,
    ) -> DomainResult<bool> {
        self.lock_service
            .release_lock(&format!("extension:approval:{}", extension_id), approver_id)
            .await
    }

    /// Try to acquire lock for extension creation (prevents duplicate requests)
    pub async fn try_acquire_creation_lock(
        &self,
        deadline_id: &str,
        student_id: &str,
    ) -> DomainResult<bool> {
        self.lock_service
            .try_lock(
                &format!("extension:creation:{}:{}", deadline_id, student_id),
                60,
                student_id,
            )
            .await
    }

    /// Release creation lock
    pub async fn release_creation_lock(
        &self,
        deadline_id: &str,
        student_id: &str,
    ) -> DomainResult<bool> {
        self.lock_service
            .release_lock(
                &format!("extension:creation:{}:{}", deadline_id, student_id),
                student_id,
            )
            .await
    }
}

/// AuthService Implementation
pub struct AuthServiceImpl {
    user_repo: Arc<dyn UserRepository>,
    jwt_service: Arc<dyn JwtServiceTrait>,
    password_service: Arc<dyn PasswordServiceTrait>,
    token_store: Arc<dyn TokenStore>,
    password_reset_store: Arc<dyn PasswordResetStore>,
    email_verification_store: Arc<dyn EmailVerificationStore>,
    rate_limiter: Arc<dyn RateLimiter>,
    email_service: Arc<dyn EmailService>,
    config: AuthConfig,
}

impl AuthServiceImpl {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        jwt_service: Arc<dyn JwtServiceTrait>,
        password_service: Arc<dyn PasswordServiceTrait>,
        token_store: Arc<dyn TokenStore>,
        password_reset_store: Arc<dyn PasswordResetStore>,
        email_verification_store: Arc<dyn EmailVerificationStore>,
        rate_limiter: Arc<dyn RateLimiter>,
        email_service: Arc<dyn EmailService>,
        config: AuthConfig,
    ) -> Self {
        Self {
            user_repo,
            jwt_service,
            password_service,
            token_store,
            password_reset_store,
            email_verification_store,
            rate_limiter,
            email_service,
            config,
        }
    }
}

#[async_trait]
impl application::services::auth::AuthService for AuthServiceImpl {
    async fn register(
        &self,
        cmd: application::services::auth::RegisterCommand,
    ) -> DomainResult<application::services::auth::AuthResponse> {
        // Check rate limit
        let rate_key = format!("register:{}", cmd.email);
        let allowed = self
            .rate_limiter
            .check_rate_limit(&rate_key, 5, 3600)
            .await?;
        if !allowed {
            return Err(DomainError::Internal("rate limited".to_string()));
        }

        // Check if user exists
        let email = Email::new(cmd.email.clone())?;
        if self.user_repo.get_by_email(&email).await?.is_some() {
            return Err(DomainError::Conflict("Email already registered".into()));
        }

        // Hash password
        let password_hash = self.password_service.hash_password(&cmd.password)?;

        // Create user
        let user = User::new(
            email,
            password_hash,
            cmd.first_name,
            cmd.last_name,
            cmd.role,
        );
        self.user_repo.create(&user).await?;

        // Send verification email if required
        if self.config.require_email_verification {
            let token = Uuid::new_v4().to_string();
            let expires_at = Utc::now() + Duration::seconds(self.config.refresh_expiration);
            self.email_verification_store
                .store_token(user.id, token.clone(), expires_at)
                .await?;
            self.email_service
                .send_template(
                    "verification",
                    &[user.email.to_string()],
                    {
                        let mut vars = HashMap::new();
                        vars.insert("token".to_string(), token.clone());
                        vars
                    },
                )
                .await?;
        }

        // Generate tokens
        let access_token = self.jwt_service.generate_access_token(&user).await?;
        let refresh_token = self.jwt_service.generate_refresh_token(user.id).await?;
        let expires_in = self.config.jwt_expiration;

        let refresh_expires_at = Utc::now() + Duration::seconds(self.config.refresh_expiration);
        self.token_store
            .store_refresh_token(user.id, refresh_token.clone(), refresh_expires_at)
            .await?;

        Ok(application::services::auth::AuthResponse {
            user: application::services::auth::UserResponse {
                id: user.id.to_string(),
                email: user.email.to_string(),
                first_name: user.first_name,
                last_name: user.last_name,
                role: user.role,
                status: user.status,
                email_verified: user.email_verified,
            },
            access_token,
            refresh_token,
            expires_in,
        })
    }

    async fn login(
        &self,
        cmd: application::services::auth::LoginCommand,
    ) -> DomainResult<application::services::auth::AuthResponse> {
        let email = Email::new(cmd.email.clone())?;
        let mut user = self
            .user_repo
            .get_by_email(&email)
            .await?
            .ok_or(DomainError::NotFound("Invalid credentials".into()))?;

        if !user.can_login() {
            return Err(DomainError::Forbidden(
                "Account locked or not verified".into(),
            ));
        }

        let password_valid = self
            .password_service
            .verify_password(&cmd.password, &user.password_hash)?;
        if !password_valid {
            user.record_failed_login();
            self.user_repo.update(&user).await?;
            return Err(DomainError::NotFound("Invalid credentials".into()));
        }

        user.record_successful_login();
        self.user_repo.update(&user).await?;

        let access_token = self.jwt_service.generate_access_token(&user).await?;
        let refresh_token = self.jwt_service.generate_refresh_token(user.id).await?;
        let expires_in = self.config.jwt_expiration;

        let refresh_expires_at = Utc::now() + Duration::seconds(self.config.refresh_expiration);
        self.token_store
            .store_refresh_token(user.id, refresh_token.clone(), refresh_expires_at)
            .await?;

        Ok(application::services::auth::AuthResponse {
            user: application::services::auth::UserResponse {
                id: user.id.to_string(),
                email: user.email.to_string(),
                first_name: user.first_name,
                last_name: user.last_name,
                role: user.role,
                status: user.status,
                email_verified: user.email_verified,
            },
            access_token,
            refresh_token,
            expires_in,
        })
    }

    async fn refresh_token(
        &self,
        refresh_token: String,
    ) -> DomainResult<application::services::auth::AuthResponse> {
        let user_id = self
            .token_store
            .validate_refresh_token(&refresh_token)
            .await?;
        let user = self
            .user_repo
            .get_by_id(user_id)
            .await?
            .ok_or(DomainError::NotFound("User not found".into()))?;

        // Revoke old refresh token
        self.token_store
            .revoke_refresh_token(&refresh_token)
            .await?;

        let access_token = self.jwt_service.generate_access_token(&user).await?;
        let new_refresh_token = self.jwt_service.generate_refresh_token(user.id).await?;
        let expires_in = self.config.jwt_expiration;

        let refresh_expires_at = Utc::now() + Duration::seconds(self.config.refresh_expiration);
        self.token_store
            .store_refresh_token(user.id, new_refresh_token.clone(), refresh_expires_at)
            .await?;

        Ok(application::services::auth::AuthResponse {
            user: application::services::auth::UserResponse {
                id: user.id.to_string(),
                email: user.email.to_string(),
                first_name: user.first_name,
                last_name: user.last_name,
                role: user.role,
                status: user.status,
                email_verified: user.email_verified,
            },
            access_token,
            refresh_token: new_refresh_token,
            expires_in,
        })
    }

    async fn logout(&self, user_id: EntityId) -> DomainResult<()> {
        self.token_store.revoke_all_user_tokens(user_id).await
    }

    async fn forgot_password(
        &self,
        cmd: application::services::auth::ForgotPasswordCommand,
    ) -> DomainResult<()> {
        let email = Email::new(cmd.email.clone())?;
        if let Some(user) = self.user_repo.get_by_email(&email).await? {
            let token = Uuid::new_v4().to_string();
            let expires_at = Utc::now() + Duration::hours(1);
            self.password_reset_store
                .store_token(user.id, token.clone(), expires_at)
                .await?;
            self.email_service
                .send_template(
                    "password_reset",
                    &[user.email.to_string()],
                    {
                        let mut vars = HashMap::new();
                        vars.insert("token".to_string(), token.clone());
                        vars
                    },
                )
                .await?;
        }
        Ok(())
    }

    async fn reset_password(
        &self,
        cmd: application::services::auth::ResetPasswordCommand,
    ) -> DomainResult<()> {
        let user_id = self.password_reset_store.validate_token(&cmd.token).await?;
        let mut user = self
            .user_repo
            .get_by_id(user_id)
            .await?
            .ok_or(DomainError::NotFound("User not found".into()))?;

        let password_hash = self
            .password_service
            .hash_password(&cmd.new_password)?;
        user.password_hash = password_hash;
        user.failed_login_attempts = 0;
        user.locked_until = None;
        user.updated_at = Utc::now();

        self.user_repo.update(&user).await?;
        self.password_reset_store.consume_token(&cmd.token).await?;

        Ok(())
    }

    async fn verify_email(&self, token: String) -> DomainResult<()> {
        let user_id = self.email_verification_store.validate_token(&token).await?;
        let mut user = self
            .user_repo
            .get_by_id(user_id)
            .await?
            .ok_or(DomainError::NotFound("User not found".into()))?;

        user.email_verified = true;
        user.status = UserStatus::Active;
        user.updated_at = Utc::now();

        self.user_repo.update(&user).await?;
        self.email_verification_store.consume_token(&token).await?;

        Ok(())
    }

    async fn change_password(
        &self,
        user_id: EntityId,
        cmd: application::services::auth::ChangePasswordCommand,
    ) -> DomainResult<()> {
        let mut user = self
            .user_repo
            .get_by_id(user_id)
            .await?
            .ok_or(DomainError::NotFound("User not found".into()))?;

        let current_valid = self
            .password_service
            .verify_password(&cmd.current_password, &user.password_hash)?;
        if !current_valid {
            return Err(DomainError::Validation(
                "Current password is incorrect".into(),
            ));
        }

        let new_hash = self
            .password_service
            .hash_password(&cmd.new_password)?;
        user.password_hash = new_hash;
        user.updated_at = Utc::now();

        self.user_repo.update(&user).await?;
        self.token_store.revoke_all_user_tokens(user_id).await?;

        Ok(())
    }

    async fn get_current_user(&self, token: &str) -> DomainResult<User> {
        let claims = self.jwt_service.validate_token(token).await?;
        let user_id = EntityId::parse(&claims.sub)?;
        self.user_repo
            .get_by_id(user_id)
            .await?
            .ok_or(DomainError::NotFound("User not found".into()))
    }

    async fn validate_token(
        &self,
        token: &str,
    ) -> DomainResult<application::services::auth::Claims> {
        let claims = self.jwt_service.validate_token(token).await?;
        Ok(application::services::auth::Claims {
            sub: claims.sub,
            email: claims.email,
            role: claims.role,
            exp: claims.exp,
            iat: claims.iat,
            jti: claims.jti,
        })
    }

    async fn update_user(
        &self,
        user_id: EntityId,
        cmd: application::services::auth::UpdateUserCommand,
    ) -> DomainResult<User> {
        let mut user = self
            .user_repo
            .get_by_id(user_id)
            .await?
            .ok_or(DomainError::NotFound("User not found".into()))?;

        if let Some(first_name) = cmd.first_name {
            user.first_name = first_name;
        }
        if let Some(last_name) = cmd.last_name {
            user.last_name = last_name;
        }
        if let Some(email) = cmd.email {
            let new_email = Email::new(email.clone())?;
            if self.user_repo.get_by_email(&new_email).await?.is_some() {
                return Err(DomainError::Conflict("Email already in use".into()));
            }
            user.email = new_email;
            user.email_verified = false;
        }
        if let Some(phone) = cmd.phone {
            user.phone = if phone.is_empty() {
                None
            } else {
                Some(PhoneNumber::new(phone.clone())?)
            };
        }
        if let Some(profile_image) = cmd.profile_image {
            user.profile_image = if profile_image.is_empty() {
                None
            } else {
                Some(profile_image)
            };
        }

        user.updated_at = Utc::now();
        self.user_repo.update(&user).await?;

        Ok(user)
    }
}


