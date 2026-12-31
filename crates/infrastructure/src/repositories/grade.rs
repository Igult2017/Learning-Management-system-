//! Grade Repository Implementation

use application::common::{
    Grade, GradeFilters, GradeListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Grade Repository Trait
#[async_trait]
pub trait GradeRepository: Send + Sync {
    async fn create(&self, grade: &Grade) -> DomainResult<Grade>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Grade>>;
    async fn get_student_grades(
        &self,
        student_id: EntityId,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<Grade>>;
    async fn get_assignment_grades(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<Grade>>;
    async fn update(&self, grade: &Grade) -> DomainResult<Grade>;
    async fn list(&self, params: GradeListParams) -> DomainResult<PaginatedResult<Grade>>;
}

/// Grade Repository Implementation
pub struct GradeRepositoryImpl {
    pool: PgPool,
}

impl GradeRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_grade(&self, row: sqlx::postgres::PgRow) -> Grade {
        Grade {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            student_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("student_id").into_bytes())),
            course_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("course_id").into_bytes())),
            assignment_id: row.get::<Option<Uuid>, _>("assignment_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            examination_id: row.get::<Option<Uuid>, _>("examination_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            quiz_id: row.get::<Option<Uuid>, _>("quiz_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            score: row.get("score"),
            max_score: row.get("max_score"),
            letter_grade: row.get::<String, _>("letter_grade").parse().unwrap_or_default(),
            feedback: row.get("feedback"),
            graded_by: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("graded_by").into_bytes())),
            graded_at: row.get("graded_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl GradeRepository for GradeRepositoryImpl {
    async fn create(&self, grade: &Grade) -> DomainResult<Grade> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO grades (id, student_id, course_id, assignment_id, examination_id, quiz_id, score, max_score, letter_grade, feedback, graded_by, graded_at, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
            id,
            Uuid::from_bytes(grade.student_id.into_bytes()),
            Uuid::from_bytes(grade.course_id.into_bytes()),
            grade.assignment_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            grade.examination_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            grade.quiz_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            grade.score,
            grade.max_score,
            grade.letter_grade.to_string(),
            grade.feedback,
            Uuid::from_bytes(grade.graded_by.into_bytes()),
            grade.graded_at,
            now,
            now,
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(Grade {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..grade.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Grade>> {
        let row = sqlx::query!(
            "SELECT * FROM grades WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_grade(r)))
    }

    async fn get_student_grades(
        &self,
        student_id: EntityId,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<Grade>> {
        let rows = if let Some(c_id) = course_id {
            sqlx::query!(
                "SELECT * FROM grades WHERE student_id = $1 AND course_id = $2",
                Uuid::from_bytes(student_id.into_bytes()),
                Uuid::from_bytes(c_id.into_bytes())
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        } else {
            sqlx::query!(
                "SELECT * FROM grades WHERE student_id = $1",
                Uuid::from_bytes(student_id.into_bytes())
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        };

        Ok(rows.into_iter().map(|r| self.map_grade(r)).collect())
    }

    async fn get_assignment_grades(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<Grade>> {
        let rows = sqlx::query!(
            "SELECT * FROM grades WHERE assignment_id = $1",
            Uuid::from_bytes(assignment_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_grade(r)).collect())
    }

    async fn update(&self, grade: &Grade) -> DomainResult<Grade> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE grades SET score = $1, max_score = $2, letter_grade = $3, feedback = $4, updated_at = $5, version = version + 1 WHERE id = $6",
            grade.score,
            grade.max_score,
            grade.letter_grade.to_string(),
            grade.feedback,
            chrono::Utc::now(),
            Uuid::from_bytes(grade.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(grade.id).await?.ok_or(DomainError::NotFound("Grade not found".into()))
    }

    async fn list(&self, params: application::common::GradeListParams) -> DomainResult<application::common::PaginatedResult<application::common::Grade>> {
        let pagination = application::common::Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = sqlx::query!(
            "SELECT * FROM grades ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM grades")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::Grade> = rows.into_iter().map(|r| self.map_grade(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }
}