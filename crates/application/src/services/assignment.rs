//! Assignment Management Services

use crate::common::{
    AssignmentFilters, AssignmentListParams, DeadlineExtension, EntityId, PaginatedResult,
    Pagination, Percentage, Sort, SubmissionFilters, SubmissionListParams,
    StudentAssignment, StudentAssignmentListParams,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::{
    Assignment, AssignmentAttachment, AssignmentQuestion, AssignmentQuestionType, AssignmentStatus, AssignmentSubmission, AssignmentType,
    SubmissionFile, SubmissionStatus,
};

/// Assignment Service
#[async_trait]
pub trait AssignmentService: Send + Sync {
    async fn create_assignment(&self, cmd: CreateAssignmentCommand) -> DomainResult<Assignment>;
    async fn get_assignment(&self, id: EntityId) -> DomainResult<Assignment>;
    async fn get_assignment_with_details(&self, id: EntityId) -> DomainResult<AssignmentDetails>;
    async fn update_assignment(
        &self,
        id: EntityId,
        cmd: UpdateAssignmentCommand,
    ) -> DomainResult<Assignment>;
    async fn delete_assignment(&self, id: EntityId) -> DomainResult<()>;
    async fn list_assignments(
        &self,
        params: AssignmentListParams,
    ) -> DomainResult<PaginatedResult<Assignment>>;
    async fn publish_assignment(&self, id: EntityId) -> DomainResult<Assignment>;
    async fn close_assignment(&self, id: EntityId) -> DomainResult<Assignment>;
    async fn add_attachment(&self, cmd: AddAttachmentCommand)
        -> DomainResult<AssignmentAttachment>;
    async fn remove_attachment(&self, attachment_id: EntityId) -> DomainResult<()>;
    async fn submit_assignment(
        &self,
        cmd: SubmitAssignmentCommand,
    ) -> DomainResult<AssignmentSubmission>;
    async fn get_submission(&self, id: EntityId) -> DomainResult<AssignmentSubmission>;
    async fn get_student_submissions(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentSubmission>>;
    async fn get_assignment_submissions(
        &self,
        assignment_id: EntityId,
        params: SubmissionListParams,
    ) -> DomainResult<PaginatedResult<AssignmentSubmission>>;
    async fn grade_submission(
        &self,
        cmd: GradeSubmissionCommand,
    ) -> DomainResult<AssignmentSubmission>;
    async fn publish_grades(&self, assignment_id: EntityId) -> DomainResult<()>;
    async fn extend_deadline(&self, cmd: ExtendDeadlineCommand) -> DomainResult<DeadlineExtension>;
    async fn get_student_assignment_status(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<AssignmentStatusInfo>;
    async fn list_student_assignments(
        &self,
        student_id: EntityId,
        params: StudentAssignmentListParams,
    ) -> DomainResult<PaginatedResult<StudentAssignment>>;
    // Question management
    async fn add_question(&self, cmd: CreateAssignmentQuestionCommand) -> DomainResult<AssignmentQuestion>;
    async fn update_question(&self, question_id: EntityId, cmd: UpdateAssignmentQuestionCommand) -> DomainResult<AssignmentQuestion>;
    async fn delete_question(&self, question_id: EntityId) -> DomainResult<()>;
    async fn list_questions(&self, assignment_id: EntityId) -> DomainResult<Vec<AssignmentQuestion>>;
    // Scheduling
    async fn schedule_assignment(&self, assignment_id: EntityId, auto_open: Option<DateTime<Utc>>, auto_close: Option<DateTime<Utc>>) -> DomainResult<Assignment>;
    async fn check_and_update_scheduled_assignments(&self) -> DomainResult<()>;
}

/// Assignment Attachment Service
#[async_trait]
pub trait AssignmentAttachmentService: Send + Sync {
    async fn upload_attachment(
        &self,
        cmd: UploadAttachmentCommand,
    ) -> DomainResult<AssignmentAttachment>;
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
    // Scheduling
    pub auto_open_date: Option<DateTime<Utc>>,
    pub auto_close_date: Option<DateTime<Utc>>,
    pub is_scheduled: bool,
    // Questions
    pub questions: Option<Vec<CreateAssignmentQuestionCommand>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAssignmentQuestionCommand {
    pub question_text: String,
    pub question_type: String, // essay, short_answer, multiple_choice, true_false, file_upload, fill_in_blank
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub points: u32,
    pub order_index: i32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAssignmentQuestionCommand {
    pub question_text: Option<String>,
    pub question_type: Option<String>,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub points: Option<u32>,
    pub order_index: Option<i32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AssignmentQuestion {
    pub id: EntityId,
    pub assignment_id: EntityId,
    pub question_text: String,
    pub question_type: String,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub points: u32,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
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

/// Paginated result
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
