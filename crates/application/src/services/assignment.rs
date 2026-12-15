//! Assignment Management Services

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

/// Assignment Service
#[async_trait]
pub trait AssignmentService: Send + Sync {
    async fn create_assignment(&self, cmd: CreateAssignmentCommand) -> DomainResult<Assignment>;
    async fn get_assignment(&self, id: EntityId) -> DomainResult<Assignment>;
    async fn get_assignment_with_details(&self, id: EntityId) -> DomainResult<AssignmentDetails>;
    async fn update_assignment(&self, id: EntityId, cmd: UpdateAssignmentCommand) -> DomainResult<Assignment>;
    async fn delete_assignment(&self, id: EntityId) -> DomainResult<()>;
    async fn list_assignments(&self, params: AssignmentListParams) -> DomainResult<PaginatedResult<Assignment>>;
    async fn publish_assignment(&self, id: EntityId) -> DomainResult<Assignment>;
    async fn close_assignment(&self, id: EntityId) -> DomainResult<Assignment>;
    async fn add_attachment(&self, cmd: AddAttachmentCommand) -> DomainResult<AssignmentAttachment>;
    async fn remove_attachment(&self, attachment_id: EntityId) -> DomainResult<()>;
    async fn submit_assignment(&self, cmd: SubmitAssignmentCommand) -> DomainResult<AssignmentSubmission>;
    async fn get_submission(&self, id: EntityId) -> DomainResult<AssignmentSubmission>;
    async fn get_student_submissions(&self, student_id: EntityId, assignment_id: EntityId) -> DomainResult<Vec<AssignmentSubmission>>;
    async fn get_assignment_submissions(&self, assignment_id: EntityId, params: SubmissionListParams) -> DomainResult<PaginatedResult<AssignmentSubmission>>;
    async fn grade_submission(&self, cmd: GradeSubmissionCommand) -> DomainResult<AssignmentSubmission>;
    async fn publish_grades(&self, assignment_id: EntityId) -> DomainResult<()>;
    async fn extend_deadline(&self, cmd: ExtendDeadlineCommand) -> DomainResult<DeadlineExtension>;
    async fn get_student_assignment_status(&self, student_id: EntityId, assignment_id: EntityId) -> DomainResult<AssignmentStatusInfo>;
}

/// Assignment Attachment Service
#[async_trait]
pub trait AssignmentAttachmentService: Send + Sync {
    async fn upload_attachment(&self, cmd: UploadAttachmentCommand) -> DomainResult<AssignmentAttachment>;
    async fn get_attachment(&self, id: EntityId) -> DomainResult<AssignmentAttachment>;
    async fn delete_attachment(&self, id: EntityId) -> DomainResult<()>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAssignmentCommand {
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: String,
    pub instructions: Option<String>,
    pub max_score: u16,
    pub weight: Percentage,
    pub release_date: DateTime<Utc>,
    pub due_date: DateTime<Utc>,
    pub late_deadline: Option<DateTime<Utc>>,
    pub grace_period_minutes: u32,
    pub late_penalty_per_day: Percentage,
    pub allowed_file_types: Vec<String>,
    pub max_file_size_mb: u32,
    pub max_submission_attempts: u8,
    pub allow_resubmission: bool,
    pub resubmission_deadline: Option<DateTime<Utc>>,
    pub plagiarism_check: bool,
    pub grade_publish_date: Option<DateTime<Utc>>,
    pub is_group_assignment: bool,
    pub max_group_size: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAssignmentCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub max_score: Option<u16>,
    pub weight: Option<Percentage>,
    pub release_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub late_deadline: Option<DateTime<Utc>>,
    pub grace_period_minutes: Option<u32>,
    pub late_penalty_per_day: Option<Percentage>,
    pub allowed_file_types: Option<Vec<String>>,
    pub max_file_size_mb: Option<u32>,
    pub max_submission_attempts: Option<u8>,
    pub allow_resubmission: Option<bool>,
    pub resubmission_deadline: Option<DateTime<Utc>>,
    pub plagiarism_check: Option<bool>,
    pub grade_publish_date: Option<DateTime<Utc>>,
    pub status: Option<AssignmentStatus>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AssignmentListParams {
    pub pagination: Pagination,
    pub filters: AssignmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AssignmentFilters {
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<AssignmentStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddAttachmentCommand {
    pub assignment_id: EntityId,
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
    pub uploaded_by: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmitAssignmentCommand {
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub group_id: Option<EntityId>,
    pub content: Option<String>,
    pub files: Vec<SubmissionFileInfo>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmissionFileInfo {
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmissionListParams {
    pub pagination: Pagination,
    pub filters: SubmissionFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SubmissionFilters {
    pub student_id: Option<EntityId>,
    pub status: Option<SubmissionStatus>,
    pub is_late: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeSubmissionCommand {
    pub submission_id: EntityId,
    pub graded_by: EntityId,
    pub score: u16,
    pub feedback: Option<String>,
    pub plagiarism_score: Option<f32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExtendDeadlineCommand {
    pub assignment_id: EntityId,
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub requested_by: EntityId,
    pub new_due_date: DateTime<Utc>,
    pub reason: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadAttachmentCommand {
    pub assignment_id: EntityId,
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
    pub uploaded_by: EntityId,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AssignmentDetails {
    pub assignment: Assignment,
    pub attachments: Vec<AssignmentAttachment>,
    pub submission_count: u32,
    pub graded_count: u32,
    pub average_score: Option<f32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AssignmentStatusInfo {
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub status: SubmissionStatus,
    pub is_open: bool,
    pub is_late: bool,
    pub due_date: DateTime<Utc>,
    pub effective_deadline: DateTime<Utc>,
    pub time_remaining: Option<chrono::Duration>,
    pub submissions_count: u8,
    pub max_attempts: u8,
    pub latest_submission: Option<AssignmentSubmission>,
}