//! Enrollment Services

use crate::common::{
    CourseEnrollment, EnrollmentFilters, EnrollmentListParams, EnrollmentStatus, EntityId,
    PaginatedResult, Pagination, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Enrollment Service
#[async_trait]
pub trait EnrollmentService: Send + Sync {
    async fn enroll_student(&self, cmd: EnrollStudentCommand) -> DomainResult<CourseEnrollment>;
    async fn drop_student(
        &self,
        enrollment_id: EntityId,
        reason: String,
    ) -> DomainResult<CourseEnrollment>;
    async fn get_enrollment(&self, id: EntityId) -> DomainResult<CourseEnrollment>;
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
    async fn update_enrollment_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment>;
    async fn get_enrollment_count(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<u32>;
    async fn check_prerequisites(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnrollStudentCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DropCourseCommand {
    pub reason: String,
}
