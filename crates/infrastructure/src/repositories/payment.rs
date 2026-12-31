//! Payment Repository Implementation

use application::common::{
    Payment, PaymentFilters, PaymentListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Payment Repository Trait
#[async_trait]
pub trait PaymentRepository: Send + Sync {
    async fn create(&self, payment: &Payment) -> DomainResult<Payment>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Payment>>;
    async fn get_invoice_payments(
        &self,
        invoice_id: EntityId,
    ) -> DomainResult<Vec<Payment>>;
    async fn update(&self, payment: &Payment) -> DomainResult<Payment>;
    async fn list(&self, params: PaymentListParams) -> DomainResult<PaginatedResult<Payment>>;
}

/// Payment Repository Implementation
pub struct PaymentRepositoryImpl {
    pool: PgPool,
}

impl PaymentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_payment(&self, row: sqlx::postgres::PgRow) -> Payment {
        Payment {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            invoice_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("invoice_id").into_bytes())),
            amount: row.get("amount"),
            currency: row.get("currency"),
            payment_method: row.get("payment_method"),
            payment_reference: row.get("payment_reference"),
            status: row.get("status"),
            paid_at: row.get("paid_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl PaymentRepository for PaymentRepositoryImpl {
    async fn create(&self, payment: &Payment) -> DomainResult<Payment> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO payments (id, invoice_id, amount, currency, payment_method, payment_reference, status, paid_at, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            id,
            Uuid::from_bytes(payment.invoice_id.into_bytes()),
            payment.amount,
            payment.currency,
            payment.payment_method,
            payment.payment_reference,
            payment.status,
            payment.paid_at,
            chrono::Utc::now(),
            chrono::Utc::now(),
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(Payment {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..payment.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Payment>> {
        let row = sqlx::query!(
            "SELECT * FROM payments WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_payment(r)))
    }

    async fn get_invoice_payments(
        &self,
        invoice_id: EntityId,
    ) -> DomainResult<Vec<Payment>> {
        let rows = sqlx::query!(
            "SELECT * FROM payments WHERE invoice_id = $1 ORDER BY paid_at DESC",
            Uuid::from_bytes(invoice_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_payment(r)).collect())
    }

    async fn update(&self, payment: &Payment) -> DomainResult<Payment> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE payments SET status = $1, paid_at = $2, updated_at = $3, version = version + 1 WHERE id = $4",
            payment.status,
            payment.paid_at,
            chrono::Utc::now(),
            Uuid::from_bytes(payment.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(payment.id).await?.ok_or(DomainError::NotFound("Payment not found".into()))
    }

    async fn list(&self, params: application::common::PaymentListParams) -> DomainResult<application::common::PaginatedResult<application::common::Payment>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM payments ORDER BY paid_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM payments")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::Payment> = rows.into_iter().map(|r| self.map_payment(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}