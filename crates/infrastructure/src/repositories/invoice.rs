//! Invoice Repository Implementation

use application::common::{
    Invoice, InvoiceFilters, InvoiceListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Invoice Repository Trait
#[async_trait]
pub trait InvoiceRepository: Send + Sync {
    async fn create(&self, invoice: &Invoice) -> DomainResult<Invoice>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Invoice>>;
    async fn get_student_invoices(
        &self,
        student_account_id: EntityId,
    ) -> DomainResult<Vec<Invoice>>;
    async fn update(&self, invoice: &Invoice) -> DomainResult<Invoice>;
    async fn list(&self, params: InvoiceListParams) -> DomainResult<PaginatedResult<Invoice>>;
}

/// Invoice Repository Implementation
pub struct InvoiceRepositoryImpl {
    pool: PgPool,
}

impl InvoiceRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_invoice(&self, row: sqlx::postgres::PgRow) -> Invoice {
        Invoice {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            student_account_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("student_account_id").into_bytes())),
            fee_structure_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("fee_structure_id").into_bytes())),
            amount: row.get("amount"),
            currency: row.get("currency"),
            status: row.get("status"),
            due_date: row.get("due_date"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl InvoiceRepository for InvoiceRepositoryImpl {
    async fn create(&self, invoice: &Invoice) -> DomainResult<Invoice> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO invoices (id, student_account_id, fee_structure_id, amount, currency, status, due_date, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            id,
            Uuid::from_bytes(invoice.student_account_id.into_bytes()),
            Uuid::from_bytes(invoice.fee_structure_id.into_bytes()),
            invoice.amount,
            invoice.currency,
            invoice.status,
            invoice.due_date,
            chrono::Utc::now(),
            chrono::Utc::now(),
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(Invoice {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..invoice.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Invoice>> {
        let row = sqlx::query!(
            "SELECT * FROM invoices WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_invoice(r)))
    }

    async fn get_student_invoices(
        &self,
        student_account_id: EntityId,
    ) -> DomainResult<Vec<Invoice>> {
        let rows = sqlx::query!(
            "SELECT * FROM invoices WHERE student_account_id = $1 ORDER BY created_at DESC",
            Uuid::from_bytes(student_account_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_invoice(r)).collect())
    }

    async fn update(&self, invoice: &Invoice) -> DomainResult<Invoice> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE invoices SET status = $1, due_date = $2, updated_at = $3, version = version + 1 WHERE id = $4",
            invoice.status,
            invoice.due_date,
            chrono::Utc::now(),
            Uuid::from_bytes(invoice.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(invoice.id).await?.ok_or(DomainError::NotFound("Invoice not found".into()))
    }

    async fn list(&self, params: application::common::InvoiceListParams) -> DomainResult<application::common::PaginatedResult<application::common::Invoice>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM invoices ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM invoices")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::Invoice> = rows.into_iter().map(|r| self.map_invoice(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}