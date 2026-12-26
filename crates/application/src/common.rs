//! Common types shared across the application layer

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub use domain::{
    AcademicEvent, AcademicStanding, AcademicTitle, AcademicYear, AcademicYearStatus,
    AccountStatus, Assignment, AssignmentRole, AssignmentStatus, AssignmentType, AttemptStatus,
    AttendanceRecord, AttendanceStatus, BankQuestion, CalendarEventType, Course,
    CourseAnnouncement, CourseCode, CourseEnrollment, CourseLevel, CourseModule,
    CoursePrerequisite, CourseStatus, CourseType, CreditHours, Deadline, DeadlineExtension,
    DeadlineExtensionStatus, DeadlineType, DegreeType, Department, DiscussionPost,
    DiscussionReaction, DiscussionStatus, DiscussionThread, Email, EmployeeNumber,
    EmploymentStatus as DomainEmploymentStatus, EnrollmentStatus, EntityId, Examination,
    ExaminationStatus, ExportFormat, Faculty, FacultyStatus, FeeStructure, FeeType, FileMetadata,
    FileType, Grade, GradeLetter, Invoice, LearningMaterial, Lecturer, LecturerCourseAssignment,
    Lesson, LessonProgress, LessonProgressStatus, MaterialType, Money, Notification,
    NotificationType, PasswordHash, Payment, PaymentMethod, PaymentStatus, Percentage, PhoneNumber,
    Program, ProgramType, QuestionDifficulty, QuestionType, Quiz, QuizAnswer, QuizAttempt,
    QuizQuestion, QuizStatus, QuizType, ReactionType, Receipt, RegistrationNumber,
    ReminderSchedule, ResultApprovalStatus, Semester, SemesterType, Student, StudentAccount,
    SubmissionStatus, User, UserRole, UserStatus,
};

pub use domain::value_objects::{PaginatedResult, Pagination, Sort};

// ============================================================================
// Filter and List Params Types (defined here to avoid circular dep with ports)
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountListParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssignmentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssignmentListParams {
    pub page: u32,
    pub per_page: u32,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttemptFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttemptListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceDateRangeParams {
    pub from_date: Option<String>,
    pub to_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceListParams {
    pub page: u32,
    pub per_page: u32,
    pub course_id: Option<EntityId>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogFilters {
    pub search: Option<String>,
    pub action: Option<String>,
    pub user_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CalendarParams {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub department_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseListParams {
    pub page: u32,
    pub per_page: u32,
    pub department_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePostCommand {
    pub thread_id: EntityId,
    pub author_id: EntityId,
    pub content: String,
    pub parent_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateThreadCommand {
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: Option<String>,
    pub is_anonymous_allowed: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineFilters {
    pub search: Option<String>,
    pub deadline_type: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineListParams {
    pub page: u32,
    pub per_page: u32,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrollmentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub program_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrollmentListParams {
    pub page: u32,
    pub per_page: u32,
    pub program_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExaminationFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExaminationListParams {
    pub page: u32,
    pub per_page: u32,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub student_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub department_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyListParams {
    pub page: u32,
    pub per_page: u32,
    pub department_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeStructureFilters {
    pub search: Option<String>,
    pub fee_type: Option<String>,
    pub program_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeStructureListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileFilters {
    pub search: Option<String>,
    pub file_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub student_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LecturerFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub department_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LecturerListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationFilters {
    pub search: Option<String>,
    pub is_read: Option<bool>,
    pub user_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub student_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostFilters {
    pub search: Option<String>,
    pub thread_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostSearchParams {
    pub query: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostSort {
    pub field: String,
    pub direction: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramFilters {
    pub search: Option<String>,
    pub degree_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionBankFilters {
    pub search: Option<String>,
    pub difficulty: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionBankListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupListParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub lesson_id: Option<EntityId>,
    pub instructor_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupDiscussionListParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
    pub group_id: Option<EntityId>,
    pub lesson_id: Option<EntityId>,
    pub instructor_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CertificateListParams {
    pub page: u32,
    pub per_page: u32,
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BlogListParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
    pub status: Option<String>,
    pub author_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttemptFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttemptListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizListParams {
    pub page: u32,
    pub per_page: u32,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReceiptFilters {
    pub search: Option<String>,
    pub student_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReceiptListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub program_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentListParams {
    pub page: u32,
    pub per_page: u32,
    pub program_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubmissionFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub assignment_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubmissionListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadFilters {
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub is_pinned: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadSearchParams {
    pub query: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadSort {
    pub field: String,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePostCommand {
    pub post_id: EntityId,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateThreadCommand {
    pub thread_id: EntityId,
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_pinned: Option<bool>,
    pub is_locked: Option<bool>,
    pub is_anonymous_allowed: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserFilters {
    pub search: Option<String>,
    pub role: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserListParams {
    pub page: u32,
    pub per_page: u32,
}

// ============================================================================
// Additional types used by queries.rs
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicCalendar {
    pub id: EntityId,
    pub title: String,
    pub event_type: String,
    pub start_date: String,
    pub end_date: String,
    pub events: Vec<AcademicEvent>,
    pub deadlines: Vec<DeadlineInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lecture {
    pub id: EntityId,
    pub course_id: EntityId,
    pub title: String,
    pub content: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredFile {
    pub id: EntityId,
    pub file_name: String,
    pub file_path: String,
    pub file_size: u64,
    pub mime_type: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineInfo {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub deadline_type: String,
    pub course_name: String,
    pub due_date: DateTime<Utc>,
    pub is_active: bool,
    pub reminder_schedule: Option<Vec<ReminderSchedule>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationChannel {
    pub id: EntityId,
    pub name: String,
    pub channel_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentGrade {
    pub student_id: EntityId,
    pub student_name: String,
    pub course_id: EntityId,
    pub course_title: String,
    pub grade: f64,
    pub letter_grade: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentProgress {
    pub student_id: EntityId,
    pub student_name: String,
    pub course_id: EntityId,
    pub completion_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcript {
    pub student_id: EntityId,
    pub student_name: String,
    pub courses: Vec<StudentGrade>,
    pub gpa: f64,
}

// ============================================================================
// Announcement types
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnnouncementFilters {
    pub search: Option<String>,
    pub is_published: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnnouncementListParams {
    pub page: u32,
    pub per_page: u32,
}

// ============================================================================
// Additional types for attendance, academic events, and course details
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceStatusSummary {
    pub total: u32,
    pub present: u32,
    pub absent: u32,
    pub late: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceSummary {
    pub course_id: EntityId,
    pub date: String,
    pub total_students: u32,
    pub participated: u32,
    pub missed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkAttendanceRecord {
    pub student_id: EntityId,
    pub participated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseAttendanceSummary {
    pub course_id: EntityId,
    pub course_title: String,
    pub total_sessions: u32,
    pub average_attendance: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAcademicEventCommand {
    pub title: String,
    pub description: Option<String>,
    pub event_type: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAcademicEventCommand {
    pub event_id: EntityId,
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: String,
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseDetails {
    pub id: EntityId,
    pub code: String,
    pub name: String,
    pub title: String,
    pub description: Option<String>,
    pub credits: u8,
    pub course_book: Option<String>,
    pub syllabus: Option<String>,
    pub course_outline: Option<String>,
    pub requirements: Option<String>,
    pub pass_points: Option<f64>,
    pub materials: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonContent {
    pub id: EntityId,
    pub title: String,
    pub introduction: String,
    pub notes: String,
    pub examples: Option<String>,
    pub resources: Vec<String>,
    pub youtube_urls: Vec<String>,
    pub article_urls: Vec<String>,
    pub book_references: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonWithContent {
    pub id: EntityId,
    pub course_id: EntityId,
    pub title: String,
    pub content: LessonContent,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentWithHead {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub head_id: Option<EntityId>,
    pub head_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacultyWithDepartments {
    pub id: EntityId,
    pub user_id: EntityId,
    pub employee_number: String,
    pub department_id: Option<EntityId>,
    pub department_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionOption {
    pub id: EntityId,
    pub question_id: EntityId,
    pub option_text: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizStatusInfo {
    pub quiz_id: EntityId,
    pub title: String,
    pub status: String,
    pub attempt_count: u32,
    pub average_score: f64,
}

// ============================================================================
// Additional types for file, grading, office hours, and program details
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileUsageStats {
    pub total_files: u32,
    pub total_size: u64,
    pub by_type: Vec<(String, u32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadUrlResponse {
    pub upload_url: String,
    pub file_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassStatistics {
    pub course_id: EntityId,
    pub total_students: u32,
    pub average_grade: f64,
    pub pass_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeCalculation {
    pub assignment_id: EntityId,
    pub max_score: f64,
    pub weight: f64,
    pub calculated_grade: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeDistribution {
    pub grade: String,
    pub count: u32,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradingSchemeValidation {
    pub is_valid: bool,
    pub total_weight: f64,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultApproval {
    pub id: EntityId,
    pub course_id: EntityId,
    pub student_id: EntityId,
    pub grade: f64,
    pub approved: bool,
    pub approved_by: Option<EntityId>,
    pub approved_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateGradeCommand {
    pub grade_id: EntityId,
    pub score: f64,
    pub letter_grade: Option<String>,
    pub published: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfficeHours {
    pub id: EntityId,
    pub lecturer_id: EntityId,
    pub day_of_week: String,
    pub start_time: String,
    pub end_time: String,
    pub location: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramWithDetails {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub degree_type: String,
    pub department_id: Option<EntityId>,
    pub department_name: Option<String>,
    pub course_count: u32,
}

// ============================================================================
// Additional types for student and user profiles
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergencyContact {
    pub id: EntityId,
    pub user_id: EntityId,
    pub name: String,
    pub phone: String,
    pub relationship: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gender {
    pub id: EntityId,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentStatus {
    pub id: EntityId,
    pub student_id: EntityId,
    pub status: String,
    pub reason: Option<String>,
    pub effective_date: String,
}
