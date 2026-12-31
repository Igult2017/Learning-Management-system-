//! Course Requirement Repository Implementation

use application::common::{
    CourseRequirement, CourseRequirementFilters, CourseRequirementListParams, EntityId,
    PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Course Requirement Repository Trait
#[async_trait]
pub trait CourseRequirementRepository: Send + Sync {
    async fn create(&self, requirement: &CourseRequirement) -> DomainResult<CourseRequirement>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseRequirement>>;
    async fn get_course_requirements(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirement>>;
    async fn update(&self, requirement: &CourseRequirement) -> DomainResult<CourseRequirement>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: CourseRequirementListParams) -> DomainResult<PaginatedResult<CourseRequirement>>;
}

/// Course Requirement Repository Implementation
pub struct CourseRequirementRepositoryImpl {
    pool: PgPool,
}

impl CourseRequirementRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_requirement(&self, row: sqlx::postgres::PgRow) -> CourseRequirement {
        CourseRequirement {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            course_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("course_id").into_bytes())),
            requirement_type: row.get("requirement_type"),
            requirement_value: row.get("requirement_value"),
            is_mandatory: row.get("is_mandatory"),
            description: row.get("description"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl CourseRequirementRepository for CourseRequirementRepositoryImpl {
    async fn create(&self, requirement: &CourseRequirement) -> DomainResult<CourseRequirement> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO course_requirements (id, course_id, requirement_type, requirement_value, is_mandatory, description, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            id,
            Uuid::from_bytes(requirement.course_id.into_bytes()),
            requirement.requirement_type,
            requirement.requirement_value,
            requirement.is_mandatory,
            requirement.description,
            now,
            now,
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(CourseRequirement {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..requirement.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseRequirement>> {
        let row = sqlx::query!(
            "SELECT * FROM course_requirements WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_requirement(r)))
    }

    async fn get_course_requirements(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirement>> {
        let rows = sqlx::query!(
            "SELECT * FROM course_requirements WHERE course_id = $1 ORDER BY created_at ASC",
            Uuid::from_bytes(course_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_requirement(r)).collect())
    }

    async fn update(&self, requirement: &CourseRequirement) -> DomainResult<CourseRequirement> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE course_requirements SET requirement_type = $1, requirement_value = $2, is_mandatory = $3, description = $4, updated_at = $5, version = version + 1 WHERE id = $6",
            requirement.requirement_type,
            requirement.requirement_value,
            requirement.is_mandatory,
            requirement.description,
            chrono::Utc::now(),
            Uuid::from_bytes(requirement.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(requirement.id).await?.ok_or(DomainError::NotFound("Course requirement not found".into()))
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM course_requirements WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list(&self, params: application::common::CourseRequirementListParams) -> DomainResult<application::common::PaginatedResult<application::common::CourseRequirement>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM course_requirements ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM course_requirements")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::CourseRequirement> = rows.into_iter().map(|r| self.map_requirement(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}