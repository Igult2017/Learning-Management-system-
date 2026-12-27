//! Assignment Repository Implementation

use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId, Pagination,
};
use sqlx::PgPool;

/// Assignment Repository Implementation
pub struct AssignmentRepositoryImpl {
    pool: PgPool,
}

impl AssignmentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl application::ports::AssignmentRepository for AssignmentRepositoryImpl {
    async fn create(&self, assignment: &Assignment) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO assignments (id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, release_date, due_date, late_deadline, grace_period_minutes, late_penalty_per_day, allowed_file_types, max_file_size_mb, max_submission_attempts, allow_resubmission, resubmission_deadline, plagiarism_check, grade_publish_date, is_group_assignment, max_group_size, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24, $25)
            "#,
            assignment.id.0 as uuid::Uuid,
            assignment.course_id.0 as uuid::Uuid,
            assignment.lecturer_id.0 as uuid::Uuid,
            assignment.title,
            assignment.description,
            assignment.instructions,
            assignment.max_score as i16,
            assignment.weight.value() as i16,
            assignment.status as AssignmentStatus,
            assignment.release_date,
            assignment.due_date,
            assignment.late_deadline,
            assignment.grace_period_minutes as i32,
            assignment.late_penalty_per_day.value() as i16,
            &assignment.allowed_file_types,
            assignment.max_file_size_mb as i32,
            assignment.max_submission_attempts as i16,
            assignment.allow_resubmission,
            assignment.resubmission_deadline,
            assignment.plagiarism_check,
            assignment.grade_publish_date,
            assignment.is_group_assignment,
            assignment.max_group_size as i16,
            assignment.created_at,
            assignment.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Assignment>> {
        let row = sqlx::query!(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, release_date, due_date, late_deadline, grace_period_minutes, late_penalty_per_day, allowed_file_types, max_file_size_mb, max_submission_attempts, allow_resubmission, resubmission_deadline, plagiarism_check, grade_publish_date, is_group_assignment, max_group_size, created_at, updated_at
            FROM assignments WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_assignment))
    }

    async fn get_with_details(
        &self,
        id: EntityId,
    ) -> DomainResult<Option<domain::AssignmentDetails>> {
        let assignment = self.get_by_id(id).await?;
        if let Some(assignment) = assignment {
            let attachments = self.get_attachments(id).await?;
            let submission_count = self.get_submission_count(id).await?;
            let graded_count = self.get_graded_count(id).await?;
            let average_score = self.get_average_score(id).await?;

            Ok(Some(domain::AssignmentDetails {
                assignment,
                attachments,
                submission_count,
                graded_count,
                average_score,
            }))
        } else {
            Ok(None)
        }
    }

    async fn update(&self, assignment: &Assignment) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE assignments SET course_id = $2, lecturer_id = $3, title = $4, description = $5, instructions = $6, max_score = $7, weight = $8, status = $9, release_date = $10, due_date = $11, late_deadline = $12, grace_period_minutes = $13, late_penalty_per_day = $14, allowed_file_types = $15, max_file_size_mb = $16, max_submission_attempts = $17, allow_resubmission = $18, resubmission_deadline = $19, plagiarism_check = $20, grade_publish_date = $21, is_group_assignment = $22, max_group_size = $23, updated_at = $24
            WHERE id = $1
            "#,
            assignment.id.0 as uuid::Uuid,
            assignment.course_id.0 as uuid::Uuid,
            assignment.lecturer_id.0 as uuid::Uuid,
            assignment.title,
            assignment.description,
            assignment.instructions,
            assignment.max_score as i16,
            assignment.weight.value() as i16,
            assignment.status as AssignmentStatus,
            assignment.release_date,
            assignment.due_date,
            assignment.late_deadline,
            assignment.grace_period_minutes as i32,
            assignment.late_penalty_per_day.value() as i16,
            &assignment.allowed_file_types,
            assignment.max_file_size_mb as i32,
            assignment.max_submission_attempts as i16,
            assignment.allow_resubmission,
            assignment.resubmission_deadline,
            assignment.plagiarism_check,
            assignment.grade_publish_date,
            assignment.is_group_assignment,
            assignment.max_group_size as i16,
            assignment.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!("DELETE FROM assignments WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: application::common::AssignmentListParams,
    ) -> DomainResult<domain::PaginatedResult<Assignment>> {
        let offset = params.pagination.offset() as i64;
        let limit = params.pagination.limit() as i64;

        let mut query = String::from(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, release_date, due_date, late_deadline, grace_period_minutes, late_penalty_per_day, allowed_file_types, max_file_size_mb, max_submission_attempts, allow_resubmission, resubmission_deadline, plagiarism_check, grade_publish_date, is_group_assignment, max_group_size, created_at, updated_at
            FROM assignments
            "#,
        );

        let mut conditions = Vec::new();
        let mut param_count = 0;

        if let Some(search) = &params.filters.search {
            param_count += 1;
            conditions.push(format!(
                "(title ILIKE ${} OR description ILIKE ${})",
                param_count, param_count
            ));
        }
        if let Some(course_id) = &params.filters.course_id {
            param_count += 1;
            conditions.push(format!("course_id = ${}", param_count));
        }
        if let Some(lecturer_id) = &params.filters.lecturer_id {
            param_count += 1;
            conditions.push(format!("lecturer_id = ${}", param_count));
        }
        if let Some(status) = &params.filters.status {
            param_count += 1;
            conditions.push(format!("status = ${}", param_count));
        }
        if let Some(from_date) = &params.filters.from_date {
            param_count += 1;
            conditions.push(format!("created_at >= ${}", param_count));
        }
        if let Some(to_date) = &params.filters.to_date {
            param_count += 1;
            conditions.push(format!("created_at <= ${}", param_count));
        }

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Assignment> = rows.into_iter().map(map_row_to_assignment).collect();

        let total = sqlx::query_scalar::<_, i64>(&format!(
            "SELECT COUNT(*) FROM assignments {}",
            if conditions.is_empty() {
                ""
            } else {
                &format!("WHERE {}", conditions.join(" AND "))
            }
        ))
        .fetch_one(&self.pool)
        .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.pagination,
        ))
    }

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Assignment>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, release_date, due_date, late_deadline, grace_period_minutes, late_penalty_per_day, allowed_file_types, max_file_size_mb, max_submission_attempts, allow_resubmission, resubmission_deadline, plagiarism_check, grade_publish_date, is_group_assignment, max_group_size, created_at, updated_at
            FROM assignments WHERE course_id = $1 ORDER BY due_date
            "#,
            course_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_assignment).collect())
    }

    async fn get_published_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Assignment>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, release_date, due_date, late_deadline, grace_period_minutes, late_penalty_per_day, allowed_file_types, max_file_size_mb, max_submission_attempts, allow_resubmission, resubmission_deadline, plagiarism_check, grade_publish_date, is_group_assignment, max_group_size, created_at, updated_at
            FROM assignments WHERE course_id = $1 AND status = 'published' ORDER BY due_date
            "#,
            course_id.0 as uuid::Uuid
        )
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
        let rows = sqlx::query!(
            r#"
            SELECT id, assignment_id, file_name, file_url, file_size, mime_type, uploaded_by, created_at
            FROM assignment_attachments WHERE assignment_id = $1
            "#,
            assignment_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_attachment).collect())
    }

    async fn get_submission_count(&self, assignment_id: EntityId) -> DomainResult<u32> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM assignment_submissions WHERE assignment_id = $1",
            assignment_id.0 as uuid::Uuid,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(count as u32)
    }

    async fn get_graded_count(&self, assignment_id: EntityId) -> DomainResult<u32> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM assignment_submissions WHERE assignment_id = $1 AND status = 'graded'",
            assignment_id.0 as uuid::Uuid
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(count as u32)
    }

    async fn get_average_score(&self, assignment_id: EntityId) -> DomainResult<Option<f32>> {
        let avg = sqlx::query_scalar::<_, Option<f64>>(
            "SELECT AVG(score::float / max_score) FROM assignment_submissions a JOIN assignments asg ON a.assignment_id = asg.id WHERE a.assignment_id = $1 AND a.status = 'graded'",
            assignment_id.0 as uuid::Uuid
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(avg.map(|v| v as f32 * 100.0))
    }
}

fn map_row_to_assignment(row: sqlx::postgres::PgRow) -> Assignment {
    Assignment {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        course_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("course_id").into_bytes(),
        )),
        lecturer_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("lecturer_id").into_bytes(),
        )),
        title: row.get("title"),
        description: row.get("description"),
        instructions: row.get("instructions"),
        max_score: row.get::<i16, _>("max_score") as u16,
        weight: Percentage::new(row.get::<i16, _>("weight") as u8).unwrap(),
        status: row.get("status"),
        release_date: row.get("release_date"),
        due_date: row.get("due_date"),
        late_deadline: row.get("late_deadline"),
        grace_period_minutes: row.get::<i32, _>("grace_period_minutes") as u32,
        late_penalty_per_day: Percentage::new(row.get::<i16, _>("late_penalty_per_day") as u8)
            .unwrap(),
        allowed_file_types: row.get("allowed_file_types"),
        max_file_size_mb: row.get::<i32, _>("max_file_size_mb") as u32,
        max_submission_attempts: row.get::<i16, _>("max_submission_attempts") as u8,
        allow_resubmission: row.get("allow_resubmission"),
        resubmission_deadline: row.get("resubmission_deadline"),
        plagiarism_check: row.get("plagiarism_check"),
        grade_publish_date: row.get("grade_publish_date"),
        is_group_assignment: row.get("is_group_assignment"),
        max_group_size: row.get::<i16, _>("max_group_size") as u8,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn map_row_to_attachment(row: sqlx::postgres::PgRow) -> AssignmentAttachment {
    AssignmentAttachment {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        assignment_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("assignment_id").into_bytes(),
        )),
        file_name: row.get("file_name"),
        file_url: row.get("file_url"),
        file_size: row.get::<i64, _>("file_size") as u64,
        mime_type: row.get("mime_type"),
        uploaded_by: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("uploaded_by").into_bytes(),
        )),
        created_at: row.get("created_at"),
    }
}
