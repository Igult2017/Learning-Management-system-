//! User Repository Implementation

use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use std::str::FromStr;
use ulid::Ulid;

/// User Repository Implementation
pub struct UserRepositoryImpl {
    pool: PgPool,
}

impl UserRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl application::ports::UserRepository for UserRepositoryImpl {
    async fn create(&self, user: &User) -> DomainResult<()> {
        sqlx::query("
            INSERT INTO users (id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            ").bind(uuid::Uuid::from_bytes(user.id.0.to_bytes())).bind(user.email.as_str()).bind(user.password_hash.as_str()).bind(&user.first_name).bind(&user.last_name).bind(user.phone.as_ref().map(|p| p.as_str())).bind(user.profile_image.as_deref()).bind(user.role.as_ref()).bind(user.status.as_ref()).bind(user.email_verified).bind(user.last_login).bind(user.failed_login_attempts as i32).bind(user.locked_until).bind(user.created_at).bind(user.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<User>> {
        let row = sqlx::query("
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users WHERE id = $1
            ").bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_user))
    }

    async fn get_by_email(&self, email: &Email) -> DomainResult<Option<User>> {
        let row = sqlx::query("
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users WHERE email = $1
            ").bind(email.as_str())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_user))
    }

    async fn update(&self, user: &User) -> DomainResult<()> {
        let result = sqlx::query("
            UPDATE users SET email = $2, password_hash = $3, first_name = $4, last_name = $5, phone = $6, profile_image = $7, role = $8, status = $9, email_verified = $10, last_login = $11, failed_login_attempts = $12, locked_until = $13, updated_at = $14, version = version + 1
            WHERE id = $1 AND version = $15
            ").bind(uuid::Uuid::from_bytes(user.id.0.to_bytes())).bind(user.email.as_str()).bind(user.password_hash.as_str()).bind(&user.first_name).bind(&user.last_name).bind(user.phone.as_ref().map(|p| p.as_str())).bind(user.profile_image.as_deref()).bind(user.role.as_ref()).bind(user.status.as_ref()).bind(user.email_verified).bind(user.last_login).bind(user.failed_login_attempts as i32).bind(user.locked_until).bind(user.updated_at).bind(user.version as i64)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(DomainError::ConcurrencyConflict(
                "User was modified by another process".into(),
            ));
        }
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM users WHERE id = $1").bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: application::common::UserListParams,
    ) -> DomainResult<domain::PaginatedResult<User>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            r#"
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at, version
            FROM users
            "#,
        );

        let mut conditions: Vec<String> = Vec::new();
        let mut param_count = 0;

        // UserListParams carries no filters; all users are returned (paginated).

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<User> = rows.into_iter().map(map_row_to_user).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_by_role(&self, role: UserRole) -> DomainResult<Vec<User>> {
        let rows = sqlx::query("
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users WHERE role = $1
            ").bind(role.as_ref())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_user).collect())
    }

    async fn count(&self) -> DomainResult<u64> {
        let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await?;
        Ok(count as u64)
    }
}

fn map_row_to_user(row: sqlx::postgres::PgRow) -> User {
    User {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        email: Email::new(row.get("email")).unwrap(),
        password_hash: row.get::<String, _>("password_hash"),
        first_name: row.get("first_name"),
        last_name: row.get("last_name"),
        phone: row
            .get::<Option<String>, _>("phone")
            .map(|p| PhoneNumber::new(p).unwrap()),
        profile_image: row.get("profile_image"),
        role: row.get::<String, _>("role").parse::<UserRole>().unwrap(),
        status: row.get::<String, _>("status").parse::<UserStatus>().unwrap(),
        email_verified: row.get("email_verified"),
        last_login: row.get("last_login"),
        failed_login_attempts: row.get::<i32, _>("failed_login_attempts") as u32,
        locked_until: row.get("locked_until"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}


