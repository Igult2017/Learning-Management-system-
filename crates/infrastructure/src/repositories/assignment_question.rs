//! Assignment Question Repository Implementation

use application::common::{
    AssignmentQuestion, EntityId, PaginatedResult, Pagination,
};
use application::ports::AssignmentQuestionRepository;
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Assignment Question Repository Implementation
pub struct AssignmentQuestionRepositoryImpl {
    pool: PgPool,
}

impl AssignmentQuestionRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_question(&self, row: sqlx::postgres::PgRow) -> AssignmentQuestion {
        AssignmentQuestion {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            assignment_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("assignment_id").into_bytes())),
            question_text: row.get("question_text"),
            question_type: row.get("question_type"),
            options: row.get("options"),
            correct_answer: row.get("correct_answer"),
            points: row.get("points"),
            order_index: row.get("order_index"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl AssignmentQuestionRepository for AssignmentQuestionRepositoryImpl {
    async fn create(&self, question: &AssignmentQuestion) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO assignment_questions (id, assignment_id, question_text, question_type, options, correct_answer, points, order_index, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            Uuid::from_bytes(question.id.into_bytes()),
            Uuid::from_bytes(question.assignment_id.into_bytes()),
            question.question_text,
            question.question_type,
            question.options,
            question.correct_answer,
            question.points as i32,
            question.order_index,
            question.created_at,
            question.updated_at,
            question.version
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AssignmentQuestion>> {
        let row = sqlx::query!(
            "SELECT * FROM assignment_questions WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_question(r)))
    }

    async fn update(&self, question: &AssignmentQuestion) -> DomainResult<AssignmentQuestion> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE assignment_questions SET question_text = $1, question_type = $2, options = $3, correct_answer = $4, points = $5, order_index = $6, updated_at = $7, version = version + 1 WHERE id = $8",
            question.question_text,
            question.question_type,
            question.options,
            question.correct_answer,
            question.points as i32,
            question.order_index,
            chrono::Utc::now(),
            Uuid::from_bytes(question.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(question.id).await?.ok_or(DomainError::NotFound("Assignment question not found".into()))
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM assignment_questions WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list_by_assignment(&self, assignment_id: EntityId) -> DomainResult<Vec<AssignmentQuestion>> {
        let rows = sqlx::query!(
            "SELECT * FROM assignment_questions WHERE assignment_id = $1 ORDER BY order_index ASC",
            Uuid::from_bytes(assignment_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_question(r)).collect())
    }
}