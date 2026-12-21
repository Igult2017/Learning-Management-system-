//! Examination Repository Implementation

use crate::database::Pagination;
use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::PgPool;
use std::collections::HashMap;

/// Examination Repository Implementation
pub struct ExaminationRepositoryImpl {
    pool: PgPool,
}

impl ExaminationRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl super::ExaminationRepository for ExaminationRepositoryImpl {
    async fn create(&self, exam: &Examination) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO examinations (id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, available_from, available_until, duration_minutes, max_attempts, randomize_questions, randomize_options, show_results_immediately, result_publish_date, pass_mark, allow_review, require_lockdown_browser, additional_time_per_student, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23)
            "#,
            exam.id.0 as uuid::Uuid,
            exam.course_id.0 as uuid::Uuid,
            exam.lecturer_id.0 as uuid::Uuid,
            exam.title,
            exam.description,
            exam.instructions,
            exam.max_score as i16,
            exam.weight.value() as i16,
            exam.status as ExaminationStatus,
            exam.available_from,
            exam.available_until,
            exam.duration_minutes as i16,
            exam.max_attempts as i16,
            exam.randomize_questions,
            exam.randomize_options,
            exam.show_results_immediately,
            exam.result_publish_date,
            exam.pass_mark.value() as i16,
            exam.allow_review,
            exam.require_lockdown_browser,
            serde_json::to_value(&exam.additional_time_per_student).unwrap(),
            exam.created_at,
            exam.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Examination>> {
        let row = sqlx::query!(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, available_from, available_until, duration_minutes, max_attempts, randomize_questions, randomize_options, show_results_immediately, result_publish_date, pass_mark, allow_review, require_lockdown_browser, additional_time_per_student, created_at, updated_at
            FROM examinations WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_examination))
    }

    async fn get_with_details(
        &self,
        id: EntityId,
    ) -> DomainResult<Option<domain::ExaminationDetails>> {
        let exam = self.get_by_id(id).await?;
        if let Some(exam) = exam {
            let questions = self.get_questions(id).await?;
            let attempt_count = self.get_attempt_count(id).await?;
            let completion_rate = self.get_completion_rate(id).await?;
            let average_score = self.get_average_score(id).await?;

            Ok(Some(domain::ExaminationDetails {
                examination: exam,
                questions,
                attempt_count,
                completion_rate,
                average_score,
            }))
        } else {
            Ok(None)
        }
    }

    async fn update(&self, exam: &Examination) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE examinations SET course_id = $2, lecturer_id = $3, title = $4, description = $5, instructions = $6, max_score = $7, weight = $8, status = $9, available_from = $10, available_until = $11, duration_minutes = $12, max_attempts = $13, randomize_questions = $14, randomize_options = $15, show_results_immediately = $16, result_publish_date = $17, pass_mark = $18, allow_review = $19, require_lockdown_browser = $20, additional_time_per_student = $21, updated_at = $22
            WHERE id = $1
            "#,
            exam.id.0 as uuid::Uuid,
            exam.course_id.0 as uuid::Uuid,
            exam.lecturer_id.0 as uuid::Uuid,
            exam.title,
            exam.description,
            exam.instructions,
            exam.max_score as i16,
            exam.weight.value() as i16,
            exam.status as ExaminationStatus,
            exam.available_from,
            exam.available_until,
            exam.duration_minutes as i16,
            exam.max_attempts as i16,
            exam.randomize_questions,
            exam.randomize_options,
            exam.show_results_immediately,
            exam.result_publish_date,
            exam.pass_mark.value() as i16,
            exam.allow_review,
            exam.require_lockdown_browser,
            serde_json::to_value(&exam.additional_time_per_student).unwrap(),
            exam.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!("DELETE FROM examinations WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: super::ExaminationListParams,
    ) -> DomainResult<domain::PaginatedResult<Examination>> {
        let offset = params.pagination.offset() as i64;
        let limit = params.pagination.limit() as i64;

        let mut query = String::from(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, available_from, available_until, duration_minutes, max_attempts, randomize_questions, randomize_options, show_results_immediately, result_publish_date, pass_mark, allow_review, require_lockdown_browser, additional_time_per_student, created_at, updated_at
            FROM examinations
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

        let items: Vec<Examination> = rows.into_iter().map(map_row_to_examination).collect();

        let total = sqlx::query_scalar::<_, i64>(&format!(
            "SELECT COUNT(*) FROM examinations {}",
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

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, available_from, available_until, duration_minutes, max_attempts, randomize_questions, randomize_options, show_results_immediately, result_publish_date, pass_mark, allow_review, require_lockdown_browser, additional_time_per_student, created_at, updated_at
            FROM examinations WHERE course_id = $1 ORDER BY available_from
            "#,
            course_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_examination).collect())
    }

    async fn get_active_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, course_id, lecturer_id, title, description, instructions, max_score, weight, status, available_from, available_until, duration_minutes, max_attempts, randomize_questions, randomize_options, show_results_immediately, result_publish_date, pass_mark, allow_review, require_lockdown_browser, additional_time_per_student, created_at, updated_at
            FROM examinations WHERE course_id = $1 AND status = 'active' ORDER BY available_from
            "#,
            course_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_examination).collect())
    }

    async fn get_available_for_student(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<Vec<Examination>> {
        let rows = sqlx::query!(
            r#"
            SELECT e.id, e.course_id, e.lecturer_id, e.title, e.description, e.instructions, e.max_score, e.weight, e.status, e.available_from, e.available_until, e.duration_minutes, e.max_attempts, e.randomize_questions, e.randomize_options, e.show_results_immediately, e.result_publish_date, e.pass_mark, e.allow_review, e.require_lockdown_browser, e.additional_time_per_student, e.created_at, e.updated_at
            FROM examinations e
            WHERE e.course_id = $1 AND e.status = 'active' AND e.available_from <= NOW() AND e.available_until >= NOW()
            AND (
                SELECT COUNT(*) FROM examination_attempts ea 
                WHERE ea.examination_id = e.id AND ea.student_id = $2
            ) < e.max_attempts
            ORDER BY e.available_from
            "#,
            course_id.0 as uuid::Uuid,
            student_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_examination).collect())
    }
}

impl ExaminationRepositoryImpl {
    async fn get_questions(
        &self,
        examination_id: EntityId,
    ) -> DomainResult<Vec<ExaminationQuestion>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, examination_id, question_text, question_type, options, correct_answer, points, order_index, explanation, tags, created_at, updated_at
            FROM examination_questions WHERE examination_id = $1 ORDER BY order_index
            "#,
            examination_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_question).collect())
    }

    async fn get_attempt_count(&self, examination_id: EntityId) -> DomainResult<u32> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM examination_attempts WHERE examination_id = $1",
            examination_id.0 as uuid::Uuid,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(count as u32)
    }

    async fn get_completion_rate(&self, examination_id: EntityId) -> DomainResult<f32> {
        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM examination_attempts WHERE examination_id = $1",
            examination_id.0 as uuid::Uuid,
        )
        .fetch_one(&self.pool)
        .await? as f32;

        let completed = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM examination_attempts WHERE examination_id = $1 AND status IN ('submitted', 'auto_submitted', 'graded')",
            examination_id.0 as uuid::Uuid
        )
        .fetch_one(&self.pool)
        .await? as f32;

        if total > 0.0 {
            Ok((completed / total) * 100.0)
        } else {
            Ok(0.0)
        }
    }

    async fn get_average_score(&self, examination_id: EntityId) -> DomainResult<Option<f32>> {
        let avg = sqlx::query_scalar::<_, Option<f64>>(
            "SELECT AVG(score::float / max_score) FROM examination_attempts ea JOIN examinations e ON ea.examination_id = e.id WHERE ea.examination_id = $1 AND ea.status IN ('submitted', 'auto_submitted', 'graded')",
            examination_id.0 as uuid::Uuid
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(avg.map(|v| v as f32 * 100.0))
    }
}

fn map_row_to_examination(row: sqlx::postgres::PgRow) -> Examination {
    let additional_time: serde_json::Value = row.get("additional_time_per_student");
    let additional_time_map: HashMap<EntityId, u16> =
        serde_json::from_value(additional_time).unwrap_or_default();

    Examination {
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
        available_from: row.get("available_from"),
        available_until: row.get("available_until"),
        duration_minutes: row.get::<i16, _>("duration_minutes") as u16,
        max_attempts: row.get::<i16, _>("max_attempts") as u8,
        randomize_questions: row.get("randomize_questions"),
        randomize_options: row.get("randomize_options"),
        show_results_immediately: row.get("show_results_immediately"),
        result_publish_date: row.get("result_publish_date"),
        pass_mark: Percentage::new(row.get::<i16, _>("pass_mark") as u8).unwrap(),
        allow_review: row.get("allow_review"),
        require_lockdown_browser: row.get("require_lockdown_browser"),
        additional_time_per_student: additional_time_map,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn map_row_to_question(row: sqlx::postgres::PgRow) -> ExaminationQuestion {
    let options: serde_json::Value = row.get("options");
    let options_vec: Vec<QuestionOption> = serde_json::from_value(options).unwrap_or_default();

    ExaminationQuestion {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        examination_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("examination_id").into_bytes(),
        )),
        question_text: row.get("question_text"),
        question_type: row.get("question_type"),
        options: options_vec,
        correct_answer: row.get("correct_answer"),
        points: row.get::<i16, _>("points") as u16,
        order: row.get::<i16, _>("order_index") as u16,
        explanation: row.get("explanation"),
        tags: row.get("tags"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

use std::collections::HashMap;
