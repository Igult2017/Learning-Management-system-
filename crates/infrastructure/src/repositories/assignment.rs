//! Assignment Repository Implementation

use application::common::{
    Assignment, AssignmentFilters, AssignmentListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Assignment Repository Trait
#[async_trait]
pub trait AssignmentRepository: Send + Sync {
    async fn create(&self, assignment: &Assignment) -> DomainResult<Assignment>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Assignment>>;
    async fn get_course_assignments(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<Assignment>>;
    async fn update(&self, assignment: &Assignment) -> DomainResult<Assignment>;
    async fn list(&self, params: AssignmentListParams) -> DomainResult<PaginatedResult<Assignment>>;
}

/// Assignment Repository Implementation
pub struct AssignmentRepositoryImpl {
    pool: PgPool,
}

impl AssignmentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_assignment(&self, row: sqlx::postgres::PgRow) -> Assignment {
        Assignment {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            course_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("course_id").into_bytes())),
            title: row.get("title"),
            description: row.get("description"),
            assignment_type: row.get("assignment_type"),
            max_score: row.get("max_score"),
            weight: row.get("weight"),
            due_date: row.get("due_date"),
            allow_late_submission: row.get("allow_late_submission"),
            late_penalty_percentage: row.get("late_penalty_percentage"),
            status: row.get("status"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl AssignmentRepository for AssignmentRepositoryImpl {
    async fn create(&self, assignment: &Assignment) -> DomainResult<Assignment> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO assignments (id, course_id, title, description, assignment_type, max_score, weight, due_date, allow_late_submission, late_penalty_percentage, status, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
            id,
            Uuid::from_bytes(assignment.course_id.into_bytes()),
            assignment.title,
            assignment.description,
            assignment.assignment_type,
            assignment.max_score,
            assignment.weight,
            assignment.due_date,
            assignment.allow_late_submission,
            assignment.late_penalty_percentage,
            assignment.status,
            now,
            now,
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(Assignment {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..assignment.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Assignment>> {
        let row = sqlx::query!(
            "SELECT * FROM assignments WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_assignment(r)))
    }

    async fn get_course_assignments(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<Assignment>> {
        let rows = sqlx::query!(
            "SELECT * FROM assignments WHERE course_id = $1 ORDER BY due_date ASC",
            Uuid::from_bytes(course_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_assignment(r)).collect())
    }

    async fn update(&self, assignment: &Assignment) -> DomainResult<Assignment> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE assignments SET title = $1, description = $2, max_score = $3, weight = $4, due_date = $5, allow_late_submission = $6, late_penalty_percentage = $7, status = $8, updated_at = $9, version = version + 1 WHERE id = $10",
            assignment.title,
            assignment.description,
            assignment.max_score,
            assignment.weight,
            assignment.due_date,
            assignment.allow_late_submission,
            assignment.late_penalty_percentage,
            assignment.status,
            chrono::Utc::now(),
            Uuid::from_bytes(assignment.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(assignment.id).await?.ok_or(DomainError::NotFound("Assignment not found".into()))
    }

    async fn list(&self, params: application::common::AssignmentListParams) -> DomainResult<application::common::PaginatedResult<application::common::Assignment>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM assignments ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM assignments")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::Assignment> = rows.into_iter().map(|r| self.map_assignment(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}