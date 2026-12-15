//! Student Management Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};

/// Student Service
#[async_trait]
pub trait StudentService: Send + Sync {
    async fn create_student(&self, cmd: CreateStudentCommand) -> DomainResult<Student>;
    async fn get_student(&self, id: EntityId) -> DomainResult<Student>;
    async fn get_student_by_user_id(&self, user_id: EntityId) -> DomainResult<Student>;
    async fn get_student_by_registration(&self, reg_number: &RegistrationNumber) -> DomainResult<Student>;
    async fn update_student(&self, id: EntityId, cmd: UpdateStudentCommand) -> DomainResult<Student>;
    async fn delete_student(&self, id: EntityId) -> DomainResult<()>;
    async fn list_students(&self, params: StudentListParams) -> DomainResult<PaginatedResult<Student>>;
    async fn enroll_student(&self, cmd: EnrollStudentCommand) -> DomainResult<CourseEnrollment>;
    async fn drop_student(&self, enrollment_id: EntityId, reason: String) -> DomainResult<CourseEnrollment>;
    async fn get_student_enrollments(&self, student_id: EntityId, semester_id: Option<EntityId>) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_student_transcript(&self, student_id: EntityId) -> DomainResult<Transcript>;
    async fn get_student_progress(&self, student_id: EntityId, course_id: EntityId) -> DomainResult<StudentProgress>;
    async fn update_student_status(&self, id: EntityId, status: StudentStatus) -> DomainResult<Student>;
}

/// Student commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateStudentCommand {
    pub user_id: EntityId,
    pub registration_number: String,
    pub date_of_birth: chrono::NaiveDate,
    pub gender: Gender,
    pub nationality: String,
    pub address: Option<String>,
    pub emergency_contact: Option<EmergencyContact>,
    pub admission_date: chrono::NaiveDate,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub academic_advisor_id: Option<EntityId>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateStudentCommand {
    pub date_of_birth: Option<chrono::NaiveDate>,
    pub gender: Option<Gender>,
    pub nationality: Option<String>,
    pub address: Option<String>,
    pub emergency_contact: Option<EmergencyContact>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub academic_advisor_id: Option<EntityId>,
    pub current_status: Option<StudentStatus>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnrollStudentCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentListParams {
    pub pagination: Pagination,
    pub filters: StudentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StudentFilters {
    pub search: Option<String>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub status: Option<StudentStatus>,
    pub academic_year_id: Option<EntityId>,
    pub semester_type: Option<SemesterType>,
}

/// Paginated result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

/// Transcript
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Transcript {
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub program_name: String,
    pub entries: Vec<TranscriptEntry>,
    pub gpa: f32,
    pub total_credits: u16,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranscriptEntry {
    pub course_code: String,
    pub course_name: String,
    pub credits: u8,
    pub grade: Grade,
    pub semester: String,
    pub academic_year: String,
}

/// Student Progress
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentProgress {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub total_lessons: u32,
    pub completed_lessons: u32,
    pub completion_percentage: f32,
    pub assignments_submitted: u32,
    pub assignments_total: u32,
    pub average_score: f32,
    pub last_activity: Option<DateTime<Utc>>,
}