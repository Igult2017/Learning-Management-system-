//! Assignment Repository Implementation

use application::common::AssignmentListParams;
use application::ports::{AssignmentDetails, AssignmentRepository};
use async_trait::async_trait;
use domain::{
    entities::{Assignment, AssignmentAttachment},
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

#[derive(Clone)]
pub struct AssignmentRepositoryImpl {
    pool: PgPool,
}

impl AssignmentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AssignmentRepository for AssignmentRepositoryImpl {
    async fn create(&self, assignment: &Assignment) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO assignments (id, course_id, title, description, max_score, weight, due_date, status, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(uuid::Uuid::from_bytes(assignment.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(assignment.course_id.0.to_bytes()))
        .bind(&assignment.title)
        .bind(&assignment.description)
        .bind(assignment.max_score)
        .bind(assignment.weight)
        .bind(assignment.due_date)
        .bind(&assignment.status)
        .bind(assignment.created_at)
        .bind(assignment.updated_at)
        .bind(assignment.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Assignment>> {
        let row = sqlx::query(
            "SELECT id, course_id, title, description, max_score, weight, due_date, status, created_at, updated_at, version
             FROM assignments WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_assignment))
    }

    async fn get_with_details(
        &self,
        id: EntityId,
    ) -> DomainResult<Option<application::ports::AssignmentDetails>> {
        let assignment = self.get_by_id(id).await?;
        if let Some(assignment) = assignment {
            let attachments = self.get_attachments(id).await?;
            Ok(Some(application::ports::AssignmentDetails {
                assignment,
                attachments,
                submission_count: 0,
            }))
        } else {
            Ok(None)
        }
    }

    async fn update(&self, assignment: &Assignment) -> DomainResult<()> {
        sqlx::query(
            "UPDATE assignments SET course_id = $2, title = $3, description = $4, max_score = $5,
             weight = $6, due_date = $7, status = $8, updated_at = $9, version = $10 WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(assignment.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(assignment.course_id.0.to_bytes()))
        .bind(&assignment.title)
        .bind(&assignment.description)
        .bind(assignment.max_score)
        .bind(assignment.weight)
        .bind(assignment.due_date)
        .bind(&assignment.status)
        .bind(assignment.updated_at)
        .bind(assignment.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM assignments WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: AssignmentListParams,
    ) -> DomainResult<domain::PaginatedResult<Assignment>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, course_id, title, description, max_score, weight, due_date, status, created_at, updated_at, version
             FROM assignments",
        );

        if let Some(course_id) = &params.course_id {
            query.push_str(&format!(
                " WHERE course_id = {}",
                uuid::Uuid::from_bytes(course_id.0.to_bytes())
            ));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Assignment> = rows.into_iter().map(map_row_to_assignment).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM assignments")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Assignment>> {
        let rows = sqlx::query(
            "SELECT id, course_id, title, description, max_score, weight, due_date, status, created_at, updated_at, version
             FROM assignments WHERE course_id = $1 ORDER BY due_date",
        )
        .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_assignment).collect())
    }

    async fn get_published_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<Assignment>> {
        let rows = sqlx::query(
            "SELECT id, course_id, title, description, max_score, weight, due_date, status, created_at, updated_at, version
             FROM assignments WHERE course_id = $1 AND status = 'published' ORDER BY due_date",
        )
        .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_assignment).collect())
    }
}

impl AssignmentRepositoryImpl {
    async fn get_attachments(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentAttachment>> {
        let rows = sqlx::query(
            "SELECT id, assignment_id, file_name, file_url, file_size, mime_type, uploaded_by, created_at
             FROM assignment_attachments WHERE assignment_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(assignment_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_attachment).collect())
    }

    async fn get_submission_count(&self, _assignment_id: EntityId) -> DomainResult<u32> {
        Ok(0)
    }

    async fn get_graded_count(&self, _assignment_id: EntityId) -> DomainResult<u32> {
        Ok(0)
    }

    async fn get_average_score(&self, _assignment_id: EntityId) -> DomainResult<Option<f32>> {
        Ok(None)
    }
}

fn map_row_to_assignment(row: sqlx::postgres::PgRow) -> Assignment {
    Assignment {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        course_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("course_id").into_bytes(),
        )),
        title: row.get("title"),
        description: row.get("description"),
        max_score: row.get("max_score"),
        weight: row.get("weight"),
        due_date: row.get("due_date"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}

fn map_row_to_attachment(row: sqlx::postgres::PgRow) -> AssignmentAttachment {
    AssignmentAttachment {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        assignment_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("assignment_id").into_bytes(),
        )),
        file_name: row.get("file_name"),
        file_url: row.get("file_url"),
        file_size: row.get::<i64, _>("file_size") as u64,
        mime_type: row.get("mime_type"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
