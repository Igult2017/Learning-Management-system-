//! Common re-exports for API handlers
//! Consolidates frequently used types to reduce import verbosity

pub use application::common::{
    AssignmentListParams, AttendanceDateRangeParams, AttendanceListParams, AttendanceSummary,
    CourseAttendanceSummary, CourseListParams, DeadlineInfo, DeadlineListParams,
    DepartmentListParams, DepartmentWithHead, EntityId, ExtensionListParams, LessonContent,
    PaginatedResult, SubmissionListParams, Sort, UserListParams,
};
pub use domain::entities::*;
pub use domain::enums::*;
pub use domain::value_objects::*;
pub use domain::errors::{DomainError, DomainResult};
pub use application::services::auth::Permission;
pub use config::AppConfig;
pub use infrastructure::auth::AuthConfig;
pub use api_common::extractors::{AuthUser, ValidatedQuery};
pub use api_common::pagination::Pagination;
pub use axum::routing::post;
pub use tower::service_fn as from_fn;


// Stub types referenced by handlers but not yet defined elsewhere
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThreadResponse {
    pub id: String,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostResponse {
    pub id: String,
    pub content: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReactionResponse {
    pub id: String,
    pub reaction_type: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThreadListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThreadFilters {
    pub search: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ThreadSearchParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostSearchParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateThreadCommand {
    pub title: String,
    pub content: String,
    pub course_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateThreadCommand {
    pub title: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreatePostCommand {
    pub content: String,
    pub thread_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdatePostCommand {
    pub content: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostFilters {
    pub search: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CalendarParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AcademicCalendar {
    pub id: String,
    pub title: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RefreshTokenCommand {
    pub refresh_token: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VerifyEmailCommand {
    pub token: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAcademicEventCommand {
    pub title: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAcademicEventCommand {
    pub title: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExaminationListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttemptListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FacultyListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FacultyWithDepartments {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StoredFile {
    pub id: String,
    pub filename: String,
    pub url: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadUrlResponse {
    pub upload_url: String,
    pub file_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileUsageStats {
    pub total_files: u64,
    pub total_size: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeStructureListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeCalculation {
    pub student_id: String,
    pub course_id: String,
    pub grade: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResultApproval {
    pub id: String,
    pub approved: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentGrade {
    pub student_id: String,
    pub course_id: String,
    pub grade: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Transcript {
    pub student_id: String,
    pub courses: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateGradeCommand {
    pub grade: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeDistribution {
    pub grade: String,
    pub count: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClassStatistics {
    pub total_students: u32,
    pub average_grade: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradingSchemeValidation {
    pub is_valid: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GroupListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GroupMember {
    pub id: String,
    pub user_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GroupDiscussionListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GroupDiscussion {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GroupDiscussionPost {
    pub id: String,
    pub content: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LatePenalty {
    pub id: String,
    pub amount: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DiscussionSettings {
    pub id: String,
    pub allow_anonymous: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LecturerListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Certificate {
    pub id: String,
    pub student_id: String,
    pub course_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlogPost {
    pub id: String,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NotificationListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProgramListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProgramWithDetails {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionBankListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuizListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DropCourseCommand {
    pub course_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateStudentStatusCommand {
    pub status: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateUserCommand {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AssignRoleCommand {
    pub user_id: String,
    pub role: String,
}
