//! Student Account Repository Implementation

use application::common::{
    StudentAccount, StudentAccountFilters, StudentAccountListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Student Account Repository Trait
#[async_trait]
pub trait StudentAccountRepository: Send + Sync {
    async fn create(&self, account: &StudentAccount) -> DomainResult<StudentAccount>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn get_by_student_id(&self, student_id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn update(&self, account: &StudentAccount) -> DomainResult<StudentAccount>;
    async fn list(&self, params: StudentAccountListParams) -> DomainResult<PaginatedResult<StudentAccount>>;
}

/// Student Account Repository Implementation
pub struct StudentAccountRepositoryImpl {
    pool: PgPool,
}

impl StudentAccountRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_account(&self, row: sqlx::postgres::PgRow) -> StudentAccount {
        StudentAccount {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            student_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("student_id").into_bytes())),
            balance: row.get("balance"),
            currency: row.get("currency"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl StudentAccountRepository for StudentAccountRepositoryImpl {
    async fn create(&self, account: &StudentAccount) -> DomainResult<StudentAccount> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO student_accounts (id, student_id, balance, currency, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            id,
            Uuid::from_bytes(account.student_id.into_bytes()),
            account.balance,
            account.currency,
            chrono::Utc::now(),
            chrono::Utc::now(),
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(StudentAccount {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..account.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAccount>> {
        let row = sqlx::query!(
            "SELECT * FROM student_accounts WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_account(r)))
    }

    async fn get_by_student_id(&self, student_id: EntityId) -> DomainResult<Option<StudentAccount>> {
        let row = sqlx::query!(
            "SELECT * FROM student_accounts WHERE student_id = $1",
            Uuid::from_bytes(student_id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_account(r)))
    }

    async fn update(&self, account: &StudentAccount) -> DomainResult<StudentAccount> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE student_accounts SET balance = $1, currency = $2, updated_at = $3, version = version + 1 WHERE id = $4",
            account.balance,
            account.currency,
            chrono::Utc::now(),
            Uuid::from_bytes(account.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(account.id).await?.ok_or(DomainError::NotFound("Student account not found".into()))
    }

    async fn list(&self, params: application::common::StudentAccountListParams) -> DomainResult<application::common::PaginatedResult<application::common::StudentAccount>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM student_accounts ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM student_accounts")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::StudentAccount> = rows.into_iter().map(|r| self.map_account(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}