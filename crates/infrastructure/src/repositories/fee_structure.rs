//! Fee Structure Repository Implementation

use application::common::{
    FeeStructure, FeeStructureFilters, FeeStructureListParams, EntityId,
    PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Fee Structure Repository Trait
#[async_trait]
pub trait FeeStructureRepository: Send + Sync {
    async fn create(&self, fee_structure: &FeeStructure) -> DomainResult<FeeStructure>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FeeStructure>>;
    async fn update(&self, fee_structure: &FeeStructure) -> DomainResult<FeeStructure>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: FeeStructureListParams) -> DomainResult<PaginatedResult<FeeStructure>>;
}

/// Fee Structure Repository Implementation
pub struct FeeStructureRepositoryImpl {
    pool: PgPool,
}

impl FeeStructureRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_fee_structure(&self, row: sqlx::postgres::PgRow) -> FeeStructure {
        FeeStructure {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            program_id: row.get::<Option<Uuid>, _>("program_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            fee_type: row.get("fee_type"),
            amount: row.get("amount"),
            currency: row.get("currency"),
            academic_year_id: row.get::<Option<Uuid>, _>("academic_year_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl FeeStructureRepository for FeeStructureRepositoryImpl {
    async fn create(&self, fee_structure: &FeeStructure) -> DomainResult<FeeStructure> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO fee_structures (id, program_id, fee_type, amount, currency, academic_year_id, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            id,
            fee_structure.program_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            fee_structure.fee_type,
            fee_structure.amount,
            fee_structure.currency,
            fee_structure.academic_year_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            chrono::Utc::now(),
            chrono::Utc::now(),
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(FeeStructure {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..fee_structure.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FeeStructure>> {
        let row = sqlx::query!(
            "SELECT * FROM fee_structures WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_fee_structure(r)))
    }

    async fn update(&self, fee_structure: &FeeStructure) -> DomainResult<FeeStructure> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE fee_structures SET program_id = $1, fee_type = $2, amount = $3, currency = $4, academic_year_id = $5, updated_at = $6, version = version + 1 WHERE id = $7",
            fee_structure.program_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            fee_structure.fee_type,
            fee_structure.amount,
            fee_structure.currency,
            fee_structure.academic_year_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            chrono::Utc::now(),
            Uuid::from_bytes(fee_structure.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(fee_structure.id).await?.ok_or(DomainError::NotFound("Fee structure not found".into()))
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM fee_structures WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list(&self, params: application::common::FeeStructureListParams) -> DomainResult<application::common::PaginatedResult<application::common::FeeStructure>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM fee_structures ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM fee_structures")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::FeeStructure> = rows.into_iter().map(|r| self.map_fee_structure(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}