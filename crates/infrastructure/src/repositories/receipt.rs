//! Receipt Repository Implementation

use application::common::{
    Receipt, ReceiptFilters, ReceiptListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Receipt Repository Trait
#[async_trait]
pub trait ReceiptRepository: Send + Sync {
    async fn create(&self, receipt: &Receipt) -> DomainResult<Receipt>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Receipt>>;
    async fn get_payment_receipt(
        &self,
        payment_id: EntityId,
    ) -> DomainResult<Option<Receipt>>;
    async fn update(&self, receipt: &Receipt) -> DomainResult<Receipt>;
    async fn list(&self, params: ReceiptListParams) -> DomainResult<PaginatedResult<Receipt>>;
}

/// Receipt Repository Implementation
pub struct ReceiptRepositoryImpl {
    pool: PgPool,
}

impl ReceiptRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_receipt(&self, row: sqlx::postgres::PgRow) -> Receipt {
        Receipt {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            payment_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("payment_id").into_bytes())),
            receipt_number: row.get("receipt_number"),
            amount: row.get("amount"),
            issued_at: row.get("issued_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl ReceiptRepository for ReceiptRepositoryImpl {
    async fn create(&self, receipt: &Receipt) -> DomainResult<Receipt> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO receipts (id, payment_id, receipt_number, amount, issued_at, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#,
            id,
            Uuid::from_bytes(receipt.payment_id.into_bytes()),
            receipt.receipt_number,
            receipt.amount,
            receipt.issued_at,
            chrono::Utc::now(),
            chrono::Utc::now(),
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(Receipt {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..receipt.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Receipt>> {
        let row = sqlx::query!(
            "SELECT * FROM receipts WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_receipt(r)))
    }

    async fn get_payment_receipt(
        &self,
        payment_id: EntityId,
    ) -> DomainResult<Option<Receipt>> {
        let row = sqlx::query!(
            "SELECT * FROM receipts WHERE payment_id = $1",
            Uuid::from_bytes(payment_id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_receipt(r)))
    }

    async fn update(&self, receipt: &Receipt) -> DomainResult<Receipt> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE receipts SET updated_at = $1, version = version + 1 WHERE id = $2",
            chrono::Utc::now(),
            Uuid::from_bytes(receipt.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(receipt.id).await?.ok_or(DomainError::NotFound("Receipt not found".into()))
    }

    async fn list(&self, params: application::common::ReceiptListParams) -> DomainResult<application::common::PaginatedResult<application::common::Receipt>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM receipts ORDER BY issued_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM receipts")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::Receipt> = rows.into_iter().map(|r| self.map_receipt(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}