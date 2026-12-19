//! Authentication Service Tests

use application::services::auth::*;
use async_trait::async_trait;
use domain::{
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Mock UserRepository for testing
struct MockUserRepo {
    users: Mutex<HashMap<EntityId, User>>,
    by_email: Mutex<HashMap<String, User>>,
}

impl MockUserRepo {
    fn new() -> Self {
        Self {
            users: Mutex::new(HashMap::new()),
            by_email: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl application::ports::UserRepository for MockUserRepo {
    async fn create(&self, user: &User) -> DomainResult<()> {
        self.users.lock().unwrap().insert(user.id, user.clone());
        self.by_email
            .lock()
            .unwrap()
            .insert(user.email.to_string(), user.clone());
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<User>> {
        Ok(self.users.lock().unwrap().get(&id).cloned())
    }

    async fn get_by_email(&self, email: &Email) -> DomainResult<Option<User>> {
        Ok(self.by_email.lock().unwrap().get(email.as_str()).cloned())
    }

    async fn update(&self, user: &User) -> DomainResult<()> {
        self.users.lock().unwrap().insert(user.id, user.clone());
        self.by_email
            .lock()
            .unwrap()
            .insert(user.email.to_string(), user.clone());
        Ok(())
    }

    async fn delete(&self, _id: EntityId) -> DomainResult<()> {
        Ok(())
    }

    async fn list(
        &self,
        _params: application::common::UserListParams,
    ) -> DomainResult<application::common::PaginatedResult<User>> {
        let items: Vec<User> = self.users.lock().unwrap().values().cloned().collect();
        Ok(application::common::PaginatedResult::new(
            items,
            0,
            application::common::Pagination::default(),
        ))
    }

    async fn get_by_role(&self, _role: UserRole) -> DomainResult<Vec<User>> {
        Ok(vec![])
    }

    async fn count(&self) -> DomainResult<u64> {
        Ok(self.users.lock().unwrap().len() as u64)
    }
}

/// Mock JwtService for testing
struct MockJwtService;

#[async_trait]
impl application::ports::JwtService for MockJwtService {
    async fn generate_access_token(&self, user: &User) -> DomainResult<String> {
        Ok(format!("access_token_{}", user.id))
    }

    async fn generate_refresh_token(&self, user_id: EntityId) -> DomainResult<String> {
        Ok(format!("refresh_token_{}", user_id))
    }

    async fn validate_token(
        &self,
        token: &str,
    ) -> DomainResult<application::services::auth::Claims> {
        let parts: Vec<&str> = token.split('_').collect();
        if parts.len() >= 2 {
            let user_id = parts[1];
            Ok(application::services::auth::Claims {
                sub: user_id.to_string(),
                email: "test@example.com".to_string(),
                role: UserRole::Student,
                exp: chrono::Utc::now().timestamp() + 3600,
                iat: chrono::Utc::now().timestamp(),
                jti: Uuid::new_v4().to_string(),
            })
        } else {
            Err(DomainError::TokenInvalid)
        }
    }
}

/// Mock PasswordService for testing
struct MockPasswordService;

#[async_trait]
impl application::ports::PasswordService for MockPasswordService {
    async fn hash_password(&self, password: &str) -> DomainResult<String> {
        Ok(format!("hashed_{}", password))
    }

    async fn verify_password(&self, password: &str, hash: &str) -> DomainResult<bool> {
        Ok(hash == format!("hashed_{}", password))
    }

    async fn validate_strength(&self, password: &str, min_length: usize) -> DomainResult<()> {
        if password.len() < min_length {
            return Err(DomainError::Validation("Password too short".into()));
        }
        Ok(())
    }
}

/// Mock TokenStore for testing
struct MockTokenStore {
    tokens: Mutex<HashMap<String, (EntityId, chrono::DateTime<chrono::Utc>)>>,
}

impl MockTokenStore {
    fn new() -> Self {
        Self {
            tokens: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl application::ports::TokenStore for MockTokenStore {
    async fn store_refresh_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: chrono::DateTime<chrono::Utc>,
    ) -> DomainResult<()> {
        self.tokens
            .lock()
            .unwrap()
            .insert(token, (user_id, expires_at));
        Ok(())
    }

    async fn validate_refresh_token(&self, token: &str) -> DomainResult<EntityId> {
        let tokens = self.tokens.lock().unwrap();
        tokens
            .get(token)
            .map(|(id, _)| *id)
            .ok_or(DomainError::TokenInvalid)
    }

    async fn revoke_refresh_token(&self, token: &str) -> DomainResult<()> {
        self.tokens.lock().unwrap().remove(token);
        Ok(())
    }

    async fn revoke_all_user_tokens(&self, _user_id: EntityId) -> DomainResult<()> {
        Ok(())
    }
}

/// Mock EmailVerificationStore for testing
struct MockEmailVerificationStore {
    tokens: Mutex<HashMap<String, (EntityId, chrono::DateTime<chrono::Utc>)>>,
}

impl MockEmailVerificationStore {
    fn new() -> Self {
        Self {
            tokens: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl application::ports::EmailVerificationStore for MockEmailVerificationStore {
    async fn store_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: chrono::DateTime<chrono::Utc>,
    ) -> DomainResult<()> {
        self.tokens
            .lock()
            .unwrap()
            .insert(token, (user_id, expires_at));
        Ok(())
    }

    async fn validate_token(&self, token: &str) -> DomainResult<EntityId> {
        let tokens = self.tokens.lock().unwrap();
        tokens
            .get(token)
            .map(|(id, _)| *id)
            .ok_or(DomainError::TokenInvalid)
    }

    async fn consume_token(&self, token: &str) -> DomainResult<()> {
        self.tokens.lock().unwrap().remove(token);
        Ok(())
    }
}

/// Mock PasswordResetStore for testing
struct MockPasswordResetStore {
    tokens: Mutex<HashMap<String, (EntityId, chrono::DateTime<chrono::Utc>)>>,
}

impl MockPasswordResetStore {
    fn new() -> Self {
        Self {
            tokens: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl application::ports::PasswordResetStore for MockPasswordResetStore {
    async fn store_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: chrono::DateTime<chrono::Utc>,
    ) -> DomainResult<()> {
        self.tokens
            .lock()
            .unwrap()
            .insert(token, (user_id, expires_at));
        Ok(())
    }

    async fn validate_token(&self, token: &str) -> DomainResult<EntityId> {
        let tokens = self.tokens.lock().unwrap();
        tokens
            .get(token)
            .map(|(id, _)| *id)
            .ok_or(DomainError::TokenInvalid)
    }

    async fn consume_token(&self, token: &str) -> DomainResult<()> {
        self.tokens.lock().unwrap().remove(token);
        Ok(())
    }
}

/// Mock RateLimiter for testing
struct MockRateLimiter;

#[async_trait]
impl application::ports::RateLimiter for MockRateLimiter {
    async fn check_rate_limit(
        &self,
        _key: &str,
        _limit: u32,
        _window_seconds: u64,
    ) -> DomainResult<bool> {
        Ok(true)
    }

    async fn increment(&self, _key: &str, _window_seconds: u64) -> DomainResult<u32> {
        Ok(1)
    }

    async fn reset(&self, _key: &str) -> DomainResult<()> {
        Ok(())
    }
}

/// Mock EmailService for testing
struct MockEmailService;

#[async_trait]
impl application::ports::EmailService for MockEmailService {
    async fn send_email(&self, _to: &Email, _subject: &str, _body: &str) -> DomainResult<()> {
        Ok(())
    }

    async fn send_verification_email(&self, _email: &Email, _token: &str) -> DomainResult<()> {
        Ok(())
    }

    async fn send_password_reset_email(&self, _email: &Email, _token: &str) -> DomainResult<()> {
        Ok(())
    }

    async fn send_bulk_email(
        &self,
        _recipients: &[Email],
        _subject: &str,
        _body: &str,
    ) -> DomainResult<()> {
        Ok(())
    }
}

fn create_test_user() -> User {
    let email = Email::new("test@example.com").unwrap();
    let password_hash = PasswordHash::new("hashed_password").unwrap();
    User::new(
        email,
        password_hash,
        "Test".to_string(),
        "User".to_string(),
        UserRole::Student,
    )
}

#[tokio::test]
async fn test_register_user() {
    let user_repo = Arc::new(MockUserRepo::new());
    let jwt_service = Arc::new(MockJwtService);
    let password_service = Arc::new(MockPasswordService);
    let token_store = Arc::new(MockTokenStore::new());
    let password_reset_store = Arc::new(MockPasswordResetStore::new());
    let email_verification_store = Arc::new(MockEmailVerificationStore::new());
    let rate_limiter = Arc::new(MockRateLimiter);
    let email_service = Arc::new(MockEmailService);

    let config = infrastructure::auth::AuthConfig::default();
    let auth_service = infrastructure::auth::AuthServiceImpl::new(
        user_repo.clone(),
        jwt_service,
        password_service,
        token_store,
        password_reset_store,
        email_verification_store,
        rate_limiter,
        email_service,
        config,
    );

    let cmd = RegisterCommand {
        email: "newuser@example.com".to_string(),
        password: "password123".to_string(),
        first_name: "New".to_string(),
        last_name: "User".to_string(),
        role: UserRole::Student,
    };

    let result = auth_service.register(cmd).await;
    assert!(result.is_ok());

    let response = result.unwrap();
    assert_eq!(response.user.email, "newuser@example.com");
    assert_eq!(response.user.first_name, "New");
    assert_eq!(response.user.last_name, "User");
    assert!(!response.access_token.is_empty());
    assert!(!response.refresh_token.is_empty());
}

#[tokio::test]
async fn test_login_success() {
    let user_repo = Arc::new(MockUserRepo::new());
    let jwt_service = Arc::new(MockJwtService);
    let password_service = Arc::new(MockPasswordService);
    let token_store = Arc::new(MockTokenStore::new());
    let password_reset_store = Arc::new(MockPasswordResetStore::new());
    let email_verification_store = Arc::new(MockEmailVerificationStore::new());
    let rate_limiter = Arc::new(MockRateLimiter);
    let email_service = Arc::new(MockEmailService);

    // Pre-create user
    let user = create_test_user();
    user_repo.create(&user).await.unwrap();

    let config = infrastructure::auth::AuthConfig::default();
    let auth_service = infrastructure::auth::AuthServiceImpl::new(
        user_repo.clone(),
        jwt_service,
        password_service.clone(),
        token_store,
        password_reset_store,
        email_verification_store,
        rate_limiter,
        email_service,
        config,
    );

    let cmd = LoginCommand {
        email: "test@example.com".to_string(),
        password: "password".to_string(),
        remember_me: false,
    };

    let result = auth_service.login(cmd).await;
    assert!(result.is_ok());

    let response = result.unwrap();
    assert_eq!(response.user.email, "test@example.com");
    assert!(!response.access_token.is_empty());
}

#[tokio::test]
async fn test_login_wrong_password() {
    let user_repo = Arc::new(MockUserRepo::new());
    let jwt_service = Arc::new(MockJwtService);
    let password_service = Arc::new(MockPasswordService);
    let token_store = Arc::new(MockTokenStore::new());
    let password_reset_store = Arc::new(MockPasswordResetStore::new());
    let email_verification_store = Arc::new(MockEmailVerificationStore::new());
    let rate_limiter = Arc::new(MockRateLimiter);
    let email_service = Arc::new(MockEmailService);

    let user = create_test_user();
    user_repo.create(&user).await.unwrap();

    let config = infrastructure::auth::AuthConfig::default();
    let auth_service = infrastructure::auth::AuthServiceImpl::new(
        user_repo.clone(),
        Arc::new(MockJwtService),
        password_service,
        Arc::new(MockTokenStore::new()),
        Arc::new(MockPasswordResetStore::new()),
        Arc::new(MockEmailVerificationStore::new()),
        Arc::new(MockRateLimiter),
        Arc::new(MockEmailService),
        config,
    );

    let cmd = LoginCommand {
        email: "test@example.com".to_string(),
        password: "wrongpassword".to_string(),
        remember_me: false,
    };

    let result = auth_service.login(cmd).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), DomainError::NotFound(_)));
}

#[tokio::test]
async fn test_change_password() {
    let user_repo = Arc::new(MockUserRepo::new());
    let jwt_service = Arc::new(MockJwtService);
    let password_service = Arc::new(MockPasswordService);
    let token_store = Arc::new(MockTokenStore::new());
    let password_reset_store = Arc::new(MockPasswordResetStore::new());
    let email_verification_store = Arc::new(MockEmailVerificationStore::new());
    let rate_limiter = Arc::new(MockRateLimiter);
    let email_service = Arc::new(MockEmailService);

    let user = create_test_user();
    user_repo.create(&user).await.unwrap();
    let user_id = user.id;

    let config = infrastructure::auth::AuthConfig::default();
    let auth_service = infrastructure::auth::AuthServiceImpl::new(
        user_repo.clone(),
        Arc::new(MockJwtService),
        password_service,
        token_store,
        Arc::new(MockPasswordResetStore::new()),
        Arc::new(MockEmailVerificationStore::new()),
        Arc::new(MockRateLimiter),
        Arc::new(MockEmailService),
        config,
    );

    let cmd = ChangePasswordCommand {
        current_password: "password".to_string(),
        new_password: "newpassword123".to_string(),
    };

    let result = auth_service.change_password(user_id, cmd).await;
    assert!(result.is_ok());

    // Verify password was changed
    let updated_user = user_repo.get_by_id(user_id).await.unwrap().unwrap();
    assert_eq!(updated_user.password_hash.as_str(), "hashed_newpassword123");
}

#[tokio::test]
async fn test_update_user_profile() {
    let user_repo = Arc::new(MockUserRepo::new());
    let jwt_service = Arc::new(MockJwtService);
    let password_service = Arc::new(MockPasswordService);
    let token_store = Arc::new(MockTokenStore::new());
    let password_reset_store = Arc::new(MockPasswordResetStore::new());
    let email_verification_store = Arc::new(MockEmailVerificationStore::new());
    let rate_limiter = Arc::new(MockRateLimiter);
    let email_service = Arc::new(MockEmailService);

    let user = create_test_user();
    user_repo.create(&user).await.unwrap();
    let user_id = user.id;

    let config = infrastructure::auth::AuthConfig::default();
    let auth_service = infrastructure::auth::AuthServiceImpl::new(
        user_repo.clone(),
        Arc::new(MockJwtService),
        Arc::new(MockPasswordService),
        token_store,
        password_reset_store,
        email_verification_store,
        rate_limiter,
        email_service,
        config,
    );

    let cmd = UpdateUserCommand {
        first_name: Some("Updated".to_string()),
        last_name: Some("Name".to_string()),
        email: Some("updated@example.com".to_string()),
        phone: Some("+2348012345678".to_string()),
        profile_image: Some("https://example.com/avatar.png".to_string()),
    };

    let result = auth_service.update_user(user_id, cmd).await;
    assert!(result.is_ok());

    let updated_user = result.unwrap();
    assert_eq!(updated_user.first_name, "Updated");
    assert_eq!(updated_user.last_name, "Name");
    assert_eq!(updated_user.email.as_str(), "updated@example.com");
    assert_eq!(
        updated_user.phone,
        Some(PhoneNumber::new("+2348012345678").unwrap())
    );
    assert_eq!(
        updated_user.profile_image,
        Some("https://example.com/avatar.png".to_string())
    );
}

#[tokio::test]
async fn test_update_user_email_conflict() {
    let user_repo = Arc::new(MockUserRepo::new());
    let jwt_service = Arc::new(MockJwtService);
    let password_service = Arc::new(MockPasswordService);
    let token_store = Arc::new(MockTokenStore::new());
    let password_reset_store = Arc::new(MockPasswordResetStore::new());
    let email_verification_store = Arc::new(MockEmailVerificationStore::new());
    let rate_limiter = Arc::new(MockRateLimiter);
    let email_service = Arc::new(MockEmailService);

    // Create two users
    let user1 = create_test_user();
    user_repo.create(&user1).await.unwrap();

    let mut user2 = create_test_user();
    user2.id = EntityId::new();
    user2.email = Email::new("user2@example.com").unwrap();
    user_repo.create(&user2).await.unwrap();
    let user2_id = user2.id;

    let config = infrastructure::auth::AuthConfig::default();
    let auth_service = infrastructure::auth::AuthServiceImpl::new(
        user_repo.clone(),
        Arc::new(MockJwtService),
        Arc::new(MockPasswordService),
        Arc::new(MockTokenStore::new()),
        Arc::new(MockPasswordResetStore::new()),
        Arc::new(MockEmailVerificationStore::new()),
        Arc::new(MockRateLimiter),
        Arc::new(MockEmailService),
        config,
    );

    // Try to update user2's email to user1's email
    let cmd = UpdateUserCommand {
        first_name: None,
        last_name: None,
        email: Some("test@example.com".to_string()),
        phone: None,
        profile_image: None,
    };

    let result = auth_service.update_user(user2_id, cmd).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), DomainError::Conflict(_)));
}
