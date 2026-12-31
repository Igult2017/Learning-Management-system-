//! Enrollment Repository Implementation

use application::common::{
    CourseEnrollment, EnrollmentFilters, EnrollmentListParams, EnrollmentStatus, EntityId,
    PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Enrollment Repository Trait
#[async_trait]
pub trait EnrollmentRepository: Send + Sync {
    async fn create(&self, enrollment: &CourseEnrollment) -> DomainResult<CourseEnrollment>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseEnrollment>>;
    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn update_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment>;
    async fn count_student_enrollments(&self, student_id: EntityId) -> DomainResult<u32>;
    async fn count_course_enrollments(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<u32>;
    async fn check_enrollment_exists(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<bool>;
}

/// Enrollment Repository Implementation
pub struct EnrollmentRepositoryImpl {
    pool: PgPool,
}

impl EnrollmentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_enrollment(&self, row: sqlx::postgres::PgRow) -> CourseEnrollment {
        CourseEnrollment {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            student_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("student_id").into_bytes())),
            course_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("course_id").into_bytes())),
            semester_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("semester_id").into_bytes())),
            status: row.get::<String, _>("status").parse::<EnrollmentStatus>().unwrap_or(EnrollmentStatus::Enrolled),
            enrolled_at: row.get("enrolled_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }
}

#[async_trait]
impl EnrollmentRepository for EnrollmentRepositoryImpl {
    async fn create(&self, enrollment: &CourseEnrollment) -> DomainResult<CourseEnrollment> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO course_enrollments (id, student_id, course_id, semester_id, status, enrolled_at, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            id,
            Uuid::from_bytes(enrollment.student_id.into_bytes()),
            Uuid::from_bytes(enrollment.course_id.into_bytes()),
            Uuid::from_bytes(enrollment.semester_id.into_bytes()),
            enrollment.status.to_string(),
            enrollment.enrolled_at,
            now,
            now,
            1
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(CourseEnrollment {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..enrollment.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseEnrollment>> {
        let row = sqlx::query!(
            "SELECT * FROM course_enrollments WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_enrollment(r)))
    }

    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        let rows = if let Some(sem_id) = semester_id {
            sqlx::query!(
                "SELECT * FROM course_enrollments WHERE student_id = $1 AND semester_id = $2",
                Uuid::from_bytes(student_id.into_bytes()),
                Uuid::from_bytes(sem_id.into_bytes())
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        } else {
            sqlx::query!(
                "SELECT * FROM course_enrollments WHERE student_id = $1",
                Uuid::from_bytes(student_id.into_bytes())
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        };

        Ok(rows.into_iter().map(|r| self.map_enrollment(r)).collect())
    }

    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        let rows = sqlx::query!(
            "SELECT * FROM course_enrollments WHERE course_id = $1 AND semester_id = $2",
            Uuid::from_bytes(course_id.into_bytes()),
            Uuid::from_bytes(semester_id.into_bytes())
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows.into_iter().map(|r| self.map_enrollment(r)).collect())
    }

    async fn update_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE course_enrollments SET status = $1, updated_at = $2, version = version + 1 WHERE id = $3",
            status.to_string(),
            now,
            Uuid::from_bytes(enrollment_id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(enrollment_id).await?.ok_or(DomainError::NotFound("Enrollment not found".into()))
    }

    async fn count_student_enrollments(&self, student_id: EntityId) -> DomainResult<u32> {
        let count = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM course_enrollments WHERE student_id = $1",
            Uuid::from_bytes(student_id.into_bytes())
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(count.unwrap_or(0) as u32)
    }

    async fn count_course_enrollments(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<u32> {
        let count = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM course_enrollments WHERE course_id = $1 AND semester_id = $2",
            Uuid::from_bytes(course_id.into_bytes()),
            Uuid::from_bytes(semester_id.into_bytes())
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(count.unwrap_or(0) as u32)
    }

    async fn check_enrollment_exists(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<bool> {
        let exists = sqlx::query_scalar!(
            "SELECT EXISTS(SELECT 1 FROM course_enrollments WHERE student_id = $1 AND course_id = $2 AND semester_id = $3)",
            Uuid::from_bytes(student_id.into_bytes()),
            Uuid::from_bytes(course_id.into_bytes()),
            Uuid::from_bytes(semester_id.into_bytes())
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(exists.unwrap_or(false))
    }
}