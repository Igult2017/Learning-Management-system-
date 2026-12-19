//! User Repository Implementation

use crate::database::Pagination;
use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::PgPool;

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
impl super::UserRepository for UserRepositoryImpl {
    async fn create(&self, user: &User) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
            user.id.0 as uuid::Uuid,
            user.email.as_str(),
            user.password_hash.as_str(),
            user.first_name,
            user.last_name,
            user.phone.as_ref().map(|p| p.as_str()),
            user.profile_image,
            user.role as UserRole,
            user.status as UserStatus,
            user.email_verified,
            user.last_login,
            user.failed_login_attempts as i32,
            user.locked_until,
            user.created_at,
            user.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<User>> {
        let row = sqlx::query!(
            r#"
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_user))
    }

    async fn get_by_email(&self, email: &Email) -> DomainResult<Option<User>> {
        let row = sqlx::query!(
            r#"
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users WHERE email = $1
            "#,
            email.as_str()
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_user))
    }

    async fn update(&self, user: &User) -> DomainResult<()> {
        let result = sqlx::query!(
            r#"
            UPDATE users SET email = $2, password_hash = $3, first_name = $4, last_name = $5, phone = $6, profile_image = $7, role = $8, status = $9, email_verified = $10, last_login = $11, failed_login_attempts = $12, locked_until = $13, updated_at = $14, version = version + 1
            WHERE id = $1 AND version = $15
            "#,
            user.id.0 as uuid::Uuid,
            user.email.as_str(),
            user.password_hash.as_str(),
            user.first_name,
            user.last_name,
            user.phone.as_ref().map(|p| p.as_str()),
            user.profile_image,
            user.role as UserRole,
            user.status as UserStatus,
            user.email_verified,
            user.last_login,
            user.failed_login_attempts as i32,
            user.locked_until,
            user.updated_at,
            user.version as i64
        )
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
        sqlx::query!("DELETE FROM users WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: super::UserListParams,
    ) -> DomainResult<domain::PaginatedResult<User>> {
        let offset = params.pagination.offset() as i64;
        let limit = params.pagination.limit() as i64;

        let mut query = String::from(
            r#"
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users
            "#,
        );

        let mut conditions = Vec::new();
        let mut param_count = 0;

        if let Some(search) = &params.filters.search {
            param_count += 1;
            conditions.push(format!(
                "(first_name ILIKE ${} OR last_name ILIKE ${} OR email ILIKE ${})",
                param_count, param_count, param_count
            ));
        }
        if let Some(role) = &params.filters.role {
            param_count += 1;
            conditions.push(format!("role = ${}", param_count));
        }
        if let Some(status) = &params.filters.status {
            param_count += 1;
            conditions.push(format!("status = ${}", param_count));
        }
        if let Some(email_verified) = &params.filters.email_verified {
            param_count += 1;
            conditions.push(format!("email_verified = ${}", param_count));
        }

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<User> = rows.into_iter().map(map_row_to_user).collect();

        let total = sqlx::query_scalar::<_, i64>(&format!(
            "SELECT COUNT(*) FROM users {}",
            if conditions.is_empty() {
                ""
            } else {
                &format!("WHERE {}", conditions.join(" AND "))
            }
        ))
        .fetch_one(&self.pool)
        .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.pagination,
        ))
    }

    async fn get_by_role(&self, role: UserRole) -> DomainResult<Vec<User>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, email, password_hash, first_name, last_name, phone, profile_image, role, status, email_verified, last_login, failed_login_attempts, locked_until, created_at, updated_at
            FROM users WHERE role = $1
            "#,
            role as UserRole
        )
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
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        email: Email::new(row.get("email")).unwrap(),
        password_hash: PasswordHash::new(row.get("password_hash")).unwrap(),
        first_name: row.get("first_name"),
        last_name: row.get("last_name"),
        phone: row
            .get::<Option<String>, _>("phone")
            .map(|p| PhoneNumber::new(p).unwrap()),
        profile_image: row.get("profile_image"),
        role: row.get("role"),
        status: row.get("status"),
        email_verified: row.get("email_verified"),
        last_login: row.get("last_login"),
        failed_login_attempts: row.get::<i32, _>("failed_login_attempts") as u32,
        locked_until: row.get("locked_until"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}
