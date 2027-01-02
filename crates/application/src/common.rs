//! Common types shared across the application layer

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub use domain::{
    AcademicEvent, AcademicStanding, AcademicTitle, AcademicYear, AcademicYearStatus,
    AccountStatus, Assignment, AssignmentRole, AssignmentStatus, AssignmentType, AttemptStatus,
    AttendanceRecord, AttendanceStatus, ApplicationStatus, BankQuestion, CalendarEventType, Course,
    CourseAnnouncement, CourseCode, CourseEnrollment, CourseLevel, CourseModule,
    CoursePrerequisite, CourseRequirement, CourseStatus, CourseType, CreditHours, Deadline, DeadlineExtension,
    DeadlineExtensionStatus, DeadlineType, DegreeType, Department, DiscussionPost,
    DiscussionReaction, DiscussionStatus, DiscussionThread, Email, EmployeeNumber,
    EligibilityRule, EnrollmentType, EmploymentStatus as DomainEmploymentStatus, EnrollmentStatus, EntityId,
    Examination,
    ExaminationQuestion, ExaminationStatus, ExportFormat, Faculty, FacultyStatus, FeeStructure, FeeType, FileMetadata,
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
pub struct StudentAssignmentListParams {
    pub pagination: Pagination,
    pub filters: StudentAssignmentFilters,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentAssignmentFilters {
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentAssignment {
    pub id: EntityId,
    pub course_id: EntityId,
    pub course_name: String,
    pub course_code: String,
    pub title: String,
    pub description: Option<String>,
    pub max_score: i32,
    pub weight: i32,
    pub due_date: Option<String>,
    pub late_deadline: Option<String>,
    pub status: String,
    pub submitted_at: Option<String>,
    pub graded_at: Option<String>,
    pub score: Option<i32>,
    pub feedback: Option<String>,
    pub submission_file_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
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
    pub media_attachments: Vec<CreateMediaAttachment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMediaAttachment {
    pub media_type: String, // "image", "video", "audio", "document"
    pub url: String,
    pub filename: String,
    pub size_bytes: u64,
    pub duration_seconds: Option<u32>,
    pub thumbnail_url: Option<String>,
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

// ============================================================================
// Finance Common Types — Dynamic configuration, accounting, budgets, payroll,
// procurement, scholarships
// ============================================================================

// --- FinancialCategory ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFinancialCategoryCommand {
    pub name: String,
    pub code: String,
    pub category_type: String,
    pub parent_id: Option<EntityId>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFinancialCategoryCommand {
    pub name: Option<String>,
    pub code: Option<String>,
    pub category_type: Option<String>,
    pub parent_id: Option<EntityId>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinancialCategoryFilters {
    pub search: Option<String>,
    pub category_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinancialCategoryListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- FinancialItem ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFinancialItemCommand {
    pub category_id: Option<EntityId>,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub default_amount: Option<i64>,
    pub currency: Option<String>,
    pub is_mandatory: Option<bool>,
    pub is_recurring: Option<bool>,
    pub is_one_time: Option<bool>,
    pub is_optional: Option<bool>,
    pub charge_rule: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFinancialItemCommand {
    pub category_id: Option<EntityId>,
    pub name: Option<String>,
    pub code: Option<String>,
    pub description: Option<String>,
    pub default_amount: Option<i64>,
    pub currency: Option<String>,
    pub is_mandatory: Option<bool>,
    pub is_recurring: Option<bool>,
    pub is_one_time: Option<bool>,
    pub is_optional: Option<bool>,
    pub charge_rule: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinancialItemFilters {
    pub search: Option<String>,
    pub category_id: Option<EntityId>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinancialItemListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- IncomeSource ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIncomeSourceCommand {
    pub name: String,
    pub source_type: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIncomeSourceCommand {
    pub name: Option<String>,
    pub source_type: Option<String>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IncomeSourceFilters {
    pub search: Option<String>,
    pub source_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IncomeSourceListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- ChartOfAccounts ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateChartOfAccountsCommand {
    pub account_code: String,
    pub account_name: String,
    pub account_type: String,
    pub parent_id: Option<EntityId>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateChartOfAccountsCommand {
    pub account_code: Option<String>,
    pub account_name: Option<String>,
    pub account_type: Option<String>,
    pub parent_id: Option<EntityId>,
    pub description: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChartOfAccountsFilters {
    pub search: Option<String>,
    pub account_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChartOfAccountsListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- JournalEntry ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateJournalEntryCommand {
    pub entry_number: String,
    pub account_id: EntityId,
    pub transaction_type: String,
    pub amount: i64,
    pub description: String,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JournalEntryFilters {
    pub search: Option<String>,
    pub account_id: Option<EntityId>,
    pub transaction_type: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JournalEntryListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- Budget ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBudgetCommand {
    pub name: String,
    pub budget_year: i32,
    pub department_id: Option<EntityId>,
    pub program_id: Option<EntityId>,
    pub total_amount: i64,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateBudgetCommand {
    pub name: Option<String>,
    pub total_amount: Option<i64>,
    pub status: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BudgetFilters {
    pub search: Option<String>,
    pub budget_year: Option<i32>,
    pub department_id: Option<EntityId>,
    pub program_id: Option<EntityId>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BudgetListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- BudgetAllocation ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBudgetAllocationCommand {
    pub budget_id: EntityId,
    pub category_id: Option<EntityId>,
    pub account_id: Option<EntityId>,
    pub allocated_amount: i64,
    pub description: Option<String>,
}

// --- Scholarship ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateScholarshipCommand {
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub total_amount: i64,
    pub start_date: String,
    pub end_date: String,
    pub eligibility_criteria: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateScholarshipCommand {
    pub name: Option<String>,
    pub total_amount: Option<i64>,
    pub status: Option<String>,
    pub end_date: Option<String>,
    pub eligibility_criteria: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScholarshipFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScholarshipListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- Sponsor ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSponsorCommand {
    pub name: String,
    pub sponsor_type: String,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSponsorCommand {
    pub name: Option<String>,
    pub sponsor_type: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SponsorFilters {
    pub search: Option<String>,
    pub sponsor_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SponsorListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- SponsorshipAllocation ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSponsorshipAllocationCommand {
    pub sponsor_id: EntityId,
    pub scholarship_id: Option<EntityId>,
    pub student_id: EntityId,
    pub amount: i64,
    pub description: Option<String>,
}

// --- PayrollRecord ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePayrollRecordCommand {
    pub staff_id: EntityId,
    pub pay_period_start: String,
    pub pay_period_end: String,
    pub basic_salary: i64,
    pub allowances: i64,
    pub deductions: i64,
    pub net_pay: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePayrollRecordCommand {
    pub basic_salary: Option<i64>,
    pub allowances: Option<i64>,
    pub deductions: Option<i64>,
    pub net_pay: Option<i64>,
    pub status: Option<String>,
    pub paid_at: Option<String>,
    pub payment_reference: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayrollRecordFilters {
    pub search: Option<String>,
    pub staff_id: Option<EntityId>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PayrollRecordListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- Supplier ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSupplierCommand {
    pub name: String,
    pub supplier_type: String,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSupplierCommand {
    pub name: Option<String>,
    pub supplier_type: Option<String>,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SupplierFilters {
    pub search: Option<String>,
    pub supplier_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SupplierListParams {
    pub page: u32,
    pub per_page: u32,
}

// --- PurchaseOrder ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePurchaseOrderCommand {
    pub supplier_id: EntityId,
    pub total_amount: i64,
    pub order_date: String,
    pub expected_delivery: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePurchaseOrderCommand {
    pub supplier_id: Option<EntityId>,
    pub total_amount: Option<i64>,
    pub status: Option<String>,
    pub expected_delivery: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PurchaseOrderFilters {
    pub search: Option<String>,
    pub supplier_id: Option<EntityId>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PurchaseOrderListParams {
    pub page: u32,
    pub per_page: u32,
}

// ============================================================================
// Course Application Common Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitApplicationCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: Option<EntityId>,
    pub personal_details: Option<String>,
    pub required_documents: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewApplicationCommand {
    pub application_id: EntityId,
    pub status: ApplicationStatus,
    pub rejection_reason: Option<String>,
    pub reviewed_by: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestPaymentCommand {
    pub application_id: EntityId,
    pub amount: i64,
    pub currency: String,
    pub payment_deadline: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyPaymentCommand {
    pub application_id: EntityId,
    pub payment_reference: String,
    pub payment_status: String,
    pub verified_by: EntityId,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApplicationFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
    pub student_id: Option<EntityId>,
    pub enrollment_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApplicationListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCourseRequirementCommand {
    pub course_id: EntityId,
    pub requirement_type: String,
    pub requirement_value: String,
    pub is_mandatory: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCourseRequirementCommand {
    pub requirement_type: Option<String>,
    pub requirement_value: Option<String>,
    pub is_mandatory: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseRequirementFilters {
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub is_mandatory: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseRequirementListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEligibilityRuleCommand {
    pub course_id: EntityId,
    pub rule_type: String,
    pub rule_value: String,
    pub is_required: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEligibilityRuleCommand {
    pub rule_type: Option<String>,
    pub rule_value: Option<String>,
    pub is_required: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EligibilityRuleFilters {
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub is_required: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EligibilityRuleListParams {
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructorStudent {
    pub id: EntityId,
    pub user_id: EntityId,
    pub registration_number: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub status: String,
    pub course_id: Option<EntityId>,
    pub course_name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstructorStudentFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub course_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstructorStudentListParams {
    pub pagination: Pagination,
    pub filters: InstructorStudentFilters,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructorCommunication {
    pub id: EntityId,
    pub instructor_id: EntityId,
    pub course_id: Option<EntityId>,
    pub recipient_type: String,
    pub recipient_ids: Option<Vec<EntityId>>,
    pub subject: String,
    pub message: String,
    pub channel: String,
    pub sent_at: String,
    pub status: String,
    pub sent_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructorCommunicationTemplate {
    pub id: EntityId,
    pub instructor_id: EntityId,
    pub name: String,
    pub subject: String,
    pub body: String,
    pub channel: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstructorCommunicationFilters {
    pub search: Option<String>,
    pub channel: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstructorCommunicationListParams {
    pub pagination: Pagination,
    pub filters: InstructorCommunicationFilters,
}

// ============================================================================
// Worker Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worker {
    pub id: EntityId,
    pub user_id: EntityId,
    pub employee_number: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub status: String,
    pub department_id: Option<EntityId>,
    pub role_title: Option<String>,
    pub hire_date: String,
    pub address: Option<String>,
    pub emergency_contact: Option<String>,
    pub emergency_phone: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerDashboard {
    pub worker_id: EntityId,
    pub worker_name: String,
    pub department: Option<String>,
    pub role_title: Option<String>,
    pub assigned_tasks: Vec<WorkerTask>,
    pub upcoming_schedule: Vec<WorkerScheduleItem>,
    pub stats: WorkerStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerStats {
    pub total_tasks: u32,
    pub completed_tasks: u32,
    pub pending_tasks: u32,
    pub upcoming_shifts: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerTask {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub assigned_at: String,
    pub due_date: Option<String>,
    pub completed_at: Option<String>,
    pub related_entity_type: Option<String>,
    pub related_entity_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerScheduleItem {
    pub id: EntityId,
    pub title: String,
    pub r#type: String,
    pub start_time: String,
    pub end_time: String,
    pub location: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerProfile {
    pub id: EntityId,
    pub user_id: EntityId,
    pub employee_number: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub status: String,
    pub department_id: Option<EntityId>,
    pub department_name: Option<String>,
    pub role_title: Option<String>,
    pub hire_date: String,
    pub address: Option<String>,
    pub emergency_contact: Option<String>,
    pub emergency_phone: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkerFilters {
    pub search: Option<String>,
    pub status: Option<String>,
    pub department_id: Option<EntityId>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkerListParams {
    pub pagination: Pagination,
    pub filters: WorkerFilters,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkerScheduleParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentAccountFilters {
    pub search: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentAccountListParams {
    pub pagination: Pagination,
    pub filters: StudentAccountFilters,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructorBlogPost {
    pub id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
    pub status: String,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructorBlogListParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub status: Option<String>,
}

impl Default for InstructorBlogListParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(20),
            status: None,
        }
    }
}

// ============================================================================
// Assignment Common Types (moved from assignment.rs for shared access)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentAttachment {
    pub id: EntityId,
    pub assignment_id: EntityId,
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
    pub uploaded_by: EntityId,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentQuestion {
    pub id: EntityId,
    pub assignment_id: EntityId,
    pub question_text: String,
    pub question_type: String,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub points: i32,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentQuestionType {
    pub id: EntityId,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAssignmentQuestionCommand {
    pub assignment_id: EntityId,
    pub question_text: String,
    pub question_type: String,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub points: u32,
    pub order_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub auto_open_date: Option<DateTime<Utc>>,
    pub auto_close_date: Option<DateTime<Utc>>,
    pub is_scheduled: bool,
    pub questions: Option<Vec<CreateAssignmentQuestionCommand>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAssignmentQuestionCommand {
    pub question_text: Option<String>,
    pub question_type: Option<String>,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub points: Option<u32>,
    pub order_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub status: Option<String>,
    // Scheduling fields
    pub auto_open_date: Option<DateTime<Utc>>,
    pub auto_close_date: Option<DateTime<Utc>>,
    pub is_scheduled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentDetails {
    pub assignment: Assignment,
    pub attachments: Vec<AssignmentAttachment>,
    pub questions: Vec<AssignmentQuestion>,
    pub submission_count: u32,
    pub graded_count: u32,
    pub average_score: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmissionFile {
    pub id: EntityId,
    pub submission_id: EntityId,
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentSubmission {
    pub id: EntityId,
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub group_id: Option<EntityId>,
    pub content: Option<String>,
    pub files: Vec<SubmissionFile>,
    pub status: SubmissionStatus,
    pub submitted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseEnrollmentInfo {
    pub id: EntityId,
    pub enrollment_type: Option<String>,
    pub price: Option<i64>,
}

// ============================================================================
// Course Application Common Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseApplicationResponse {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: Option<EntityId>,
    pub enrollment_type: String,
    pub status: String,
    pub personal_details: Option<String>,
    pub required_documents: Option<String>,
    pub applied_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<EntityId>,
    pub rejection_reason: Option<String>,
    pub payment_reference: Option<String>,
    pub payment_deadline: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationDocumentResponse {
    pub id: EntityId,
    pub application_id: EntityId,
    pub document_type: String,
    pub document_name: String,
    pub file_url: String,
    pub uploaded_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EligibilityRuleResponse {
    pub id: EntityId,
    pub course_id: EntityId,
    pub rule_type: String,
    pub rule_value: String,
    pub is_required: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseRequirementResponse {
    pub id: EntityId,
    pub course_id: EntityId,
    pub requirement_type: String,
    pub requirement_value: String,
    pub is_mandatory: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ============================================================================
// Finance Common Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeStructureCreateData {
    pub program_id: Option<EntityId>,
    pub fee_type: String,
    pub amount: i64,
    pub currency: Option<String>,
    pub academic_year_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceCreateData {
    pub student_account_id: EntityId,
    pub fee_structure_id: Option<EntityId>,
    pub amount: i64,
    pub currency: Option<String>,
    pub due_date: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentCreateData {
    pub invoice_id: EntityId,
    pub amount: i64,
    pub currency: Option<String>,
    pub payment_method: String,
    pub payment_reference: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInvoiceCommand {
    pub student_account_id: EntityId,
    pub fee_structure_id: EntityId,
    pub amount: i64,
    pub currency: Option<String>,
    pub due_date: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialReport {
    pub total_revenue: i64,
    pub total_outstanding: i64,
    pub total_refunds: i64,
    pub fee_collection_rate: f64,
    pub by_fee_type: Vec<FeeTypeRevenue>,
    pub by_program: Vec<ProgramRevenue>,
    pub recent_payments: Vec<Payment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeTypeRevenue {
    pub fee_type: String,
    pub amount: i64,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramRevenue {
    pub program_id: EntityId,
    pub program_name: String,
    pub amount: i64,
    pub count: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinancialReportParams {
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub program_id: Option<EntityId>,
    pub fee_type: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinancialExportParams {
    pub format: String,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub program_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationDetails {
    pub examination: Examination,
    pub questions: Vec<ExaminationQuestion>,
    pub attempt_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizDetails {
    pub quiz: Quiz,
    pub questions: Vec<QuizQuestion>,
    pub attempt_count: u32,
}
