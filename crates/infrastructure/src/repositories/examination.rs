//! Examination Repository Implementation

use application::common::ExaminationListParams;
use application::ports::{ExaminationDetails, ExaminationRepository};
use async_trait::async_trait;
use domain::{
    entities::{Examination, ExaminationQuestion},
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

#[derive(Clone)]
pub struct ExaminationRepositoryImpl {
    pool: PgPool,
}

impl ExaminationRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ExaminationRepository for ExaminationRepositoryImpl {
    async fn create(&self, exam: &Examination) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO examinations (id, course_id, title, description, max_score, weight, start_time, end_time, status, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(uuid::Uuid::from_bytes(exam.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(exam.course_id.0.to_bytes()))
        .bind(&exam.title)
        .bind(&exam.description)
        .bind(exam.max_score)
        .bind(exam.weight)
        .bind(exam.start_time)
        .bind(exam.end_time)
        .bind(&exam.status)
        .bind(exam.created_at)
        .bind(exam.updated_at)
        .bind(exam.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Examination>> {
        let row = sqlx::query(
            "SELECT id, course_id, title, description, max_score, weight, start_time, end_time, status, created_at, updated_at, version
             FROM examinations WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_examination))
    }

    async fn update(&self, exam: &Examination) -> DomainResult<()> {
        sqlx::query(
            "UPDATE examinations SET course_id = $2, title = $3, description = $4, max_score = $5,
             weight = $6, start_time = $7, end_time = $8, status = $9, updated_at = $10, version = $11
             WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(exam.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(exam.course_id.0.to_bytes()))
        .bind(&exam.title)
        .bind(&exam.description)
        .bind(exam.max_score)
        .bind(exam.weight)
        .bind(exam.start_time)
        .bind(exam.end_time)
        .bind(&exam.status)
        .bind(exam.updated_at)
        .bind(exam.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM examinations WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: ExaminationListParams,
    ) -> DomainResult<domain::PaginatedResult<Examination>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, course_id, title, description, max_score, weight, start_time, end_time, status, created_at, updated_at, version
             FROM examinations",
        );

        query.push_str(" ORDER BY start_time");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Examination> = rows.into_iter().map(map_row_to_examination).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM examinations")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_with_details(
        &self,
        id: EntityId,
    ) -> DomainResult<Option<application::ports::ExaminationDetails>> {
        let exam = self.get_by_id(id).await?;
        if let Some(exam) = exam {
            Ok(Some(application::ports::ExaminationDetails {
                examination: exam,
                questions: vec![],
                attempt_count: 0,
            }))
        } else {
            Ok(None)
        }
    }

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>> {
        let rows = sqlx::query(
            "SELECT id, course_id, title, description, max_score, weight, start_time, end_time, status, created_at, updated_at, version
             FROM examinations WHERE course_id = $1 ORDER BY start_time",
        )
        .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_examination).collect())
    }

    async fn get_active_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<Examination>> {
        let rows = sqlx::query(
            "SELECT id, course_id, title, description, max_score, weight, start_time, end_time, status, created_at, updated_at, version
             FROM examinations WHERE course_id = $1 AND status = 'active' ORDER BY start_time",
        )
        .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_examination).collect())
    }

    async fn get_available_for_student(
        &self,
        _student_id: EntityId,
        _course_id: EntityId,
    ) -> DomainResult<Vec<Examination>> {
        Ok(vec![])
    }
}

fn map_row_to_examination(row: sqlx::postgres::PgRow) -> Examination {
    Examination {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        course_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("course_id").into_bytes(),
        )),
        title: row.get("title"),
        description: row.get("description"),
        max_score: row.get("max_score"),
        weight: row.get("weight"),
        start_time: row.get("start_time"),
        end_time: row.get("end_time"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
