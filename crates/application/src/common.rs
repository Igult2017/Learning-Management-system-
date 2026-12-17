//! Common types shared across the application layer

use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
};
use serde::{Deserialize, Serialize};

/// Re-export domain types for convenience
pub use domain::{
    EntityId,
    Pagination,
    Sort,
    SortDirection,
    TimeRange,
    Percentage,
    Money,
    CourseCode,
    CreditHours,
    RegistrationNumber,
    EmployeeNumber,
    Email,
    PasswordHash,
    PhoneNumber,
    UserRole,
    UserStatus,
    EnrollmentStatus,
    AcademicYearStatus,
    SemesterType,
    CourseStatus,
    CourseType,
    CourseLevel,
    AssignmentStatus,
    SubmissionStatus,
    ExaminationStatus,
    AttemptStatus,
    QuizStatus,
    QuestionType,
    AttendanceStatus,
    FeeType,
    PaymentStatus,
    PaymentMethod,
    DeadlineType,
    NotificationType,
    FileType,
    QuizType,
    AssignmentType,
    DegreeType,
    EmploymentStatus as DomainEmploymentStatus,
    AcademicTitle,
    ResultApprovalStatus,
    GradeLetter,
    Grade,
    CalendarEventType,
    DeadlineExtensionStatus,
    QuestionDifficulty,
    MaterialType,
    FacultyStatus,
    ProgramType,
    ExportFormat,
    User,
    Student,
    Course,
    Assignment,
    Examination,
    Quiz,
    Department,
    Faculty,
    Program,
    Invoice,
    Payment,
    Notification,
    CourseEnrollment,
    Lecturer,
    AcademicYear,
    Semester,
    FeeStructure,
    StudentAccount,
    Receipt,
    CourseModule,
    Lesson,
    LearningMaterial,
    MaterialType,
    LessonProgress,
    LessonProgressStatus,
    CourseAnnouncement,
    AssignmentRole,
    LecturerCourseAssignment,
    DeadlineExtension,
    BankQuestion,
    AcademicEvent,
    AttendanceRecord,
    FileMetadata,
    StoredFile,
    NotificationChannel,
    CoursePrerequisite,
    LecturerCourseAssignment,
    CourseModule,
    Lesson,
    AttendanceStatusSummary,
};

/// Paginated result (application-specific generic wrapper)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: Pagination) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: pagination.page,
            per_page: pagination.per_page,
            total_pages,
        }
    }
}

/// Calendar parameters
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CalendarParams {
    pub start_date: chrono::DateTime<chrono::Utc>,
    pub end_date: chrono::DateTime<chrono::Utc>,
    pub course_ids: Vec<EntityId>,
    pub event_types: Vec<CalendarEventType>,
}

/// Attendance date range params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceDateRangeParams {
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
}

/// Notification channel
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationChannel {
    Email,
    Sms,
    Push,
    InApp,
}

/// Lesson progress status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LessonProgressStatus {
    NotStarted,
    InProgress,
    Completed,
    Skipped,
}

/// Question bank list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionBankListParams {
    pub pagination: Pagination,
    pub filters: QuestionBankFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionBankFilters {
    pub question_type: Option<QuestionType>,
    pub difficulty: Option<QuestionDifficulty>,
    pub created_by: Option<EntityId>,
    pub tags: Option<Vec<String>>,
}

/// Assignment list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssignmentListParams {
    pub pagination: Pagination,
    pub filters: AssignmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssignmentFilters {
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<AssignmentStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Submission list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubmissionListParams {
    pub pagination: Pagination,
    pub filters: SubmissionFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubmissionFilters {
    pub student_id: Option<EntityId>,
    pub assignment_id: Option<EntityId>,
    pub status: Option<SubmissionStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Examination list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExaminationListParams {
    pub pagination: Pagination,
    pub filters: ExaminationFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExaminationFilters {
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<ExaminationStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Attempt list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttemptListParams {
    pub pagination: Pagination,
    pub filters: AttemptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttemptFilters {
    pub student_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub status: Option<AttemptStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Quiz list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizListParams {
    pub pagination: Pagination,
    pub filters: QuizFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizFilters {
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub quiz_type: Option<QuizType>,
    pub status: Option<QuizStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Quiz attempt list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttemptListParams {
    pub pagination: Pagination,
    pub filters: QuizAttemptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttemptFilters {
    pub student_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub status: Option<AttemptStatus>,
}

/// Deadline list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineListParams {
    pub pagination: Pagination,
    pub filters: DeadlineFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineFilters {
    pub deadline_type: Option<DeadlineType>,
    pub course_id: Option<EntityId>,
    pub is_active: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Extension list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionListParams {
    pub pagination: Pagination,
    pub filters: ExtensionFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionFilters {
    pub status: Option<DeadlineExtensionStatus>,
    pub course_id: Option<EntityId>,
    pub deadline_id: Option<EntityId>,
}

/// Attendance list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceListParams {
    pub pagination: Pagination,
    pub filters: AttendanceFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceFilters {
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub status: Option<AttendanceStatus>,
    pub from_date: Option<chrono::NaiveDate>,
    pub to_date: Option<chrono::NaiveDate>,
}

/// Attendance date range params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceDateRangeParams {
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
}

/// Notification list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationListParams {
    pub pagination: Pagination,
    pub filters: NotificationFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationFilters {
    pub user_id: Option<EntityId>,
    pub notification_type: Option<NotificationType>,
    pub is_read: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Fee structure list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeStructureListParams {
    pub pagination: Pagination,
    pub filters: FeeStructureFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeStructureFilters {
    pub program_id: Option<EntityId>,
    pub academic_year_id: Option<EntityId>,
    pub fee_type: Option<FeeType>,
    pub is_mandatory: Option<bool>,
}

/// Invoice list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceListParams {
    pub pagination: Pagination,
    pub filters: InvoiceFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceFilters {
    pub student_id: Option<EntityId>,
    pub status: Option<PaymentStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Payment list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentListParams {
    pub pagination: Pagination,
    pub filters: PaymentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentFilters {
    pub student_id: Option<EntityId>,
    pub invoice_id: Option<EntityId>,
    pub status: Option<PaymentStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Account list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountListParams {
    pub pagination: Pagination,
    pub filters: AccountFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountFilters {
    pub status: Option<AccountStatus>,
    pub program_id: Option<EntityId>,
}

/// Receipt list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReceiptListParams {
    pub pagination: Pagination,
    pub filters: ReceiptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReceiptFilters {
    pub student_id: Option<EntityId>,
    pub from_date: Option<chrono::NaiveDate>,
    pub to_date: Option<chrono::NaiveDate>,
}

/// Audit log list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogListParams {
    pub pagination: Pagination,
    pub filters: AuditLogFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogFilters {
    pub user_id: Option<EntityId>,
    pub entity_type: Option<String>,
    pub entity_id: Option<EntityId>,
    pub action: Option<String>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// File list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileListParams {
    pub pagination: Pagination,
    pub filters: FileFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileFilters {
    pub file_type: Option<FileType>,
    pub uploaded_by: Option<EntityId>,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_public: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// User list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserListParams {
    pub pagination: Pagination,
    pub filters: UserFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserFilters {
    pub search: Option<String>,
    pub role: Option<UserRole>,
    pub status: Option<UserStatus>,
    pub email_verified: Option<bool>,
}

/// Student list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentListParams {
    pub pagination: Pagination,
    pub filters: StudentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentFilters {
    pub search: Option<String>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub enrollment_status: Option<EnrollmentStatus>,
    pub academic_year_id: Option<EntityId>,
}

/// Lecturer list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LecturerListParams {
    pub pagination: Pagination,
    pub filters: LecturerFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LecturerFilters {
    pub search: Option<String>,
    pub department_id: Option<EntityId>,
    pub employment_status: Option<DomainEmploymentStatus>,
}

/// Faculty list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyListParams {
    pub pagination: Pagination,
    pub filters: FacultyFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyFilters {
    pub search: Option<String>,
    pub status: Option<FacultyStatus>,
}

/// Department list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentListParams {
    pub pagination: Pagination,
    pub filters: DepartmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentFilters {
    pub search: Option<String>,
    pub faculty_id: Option<EntityId>,
    pub has_head: Option<bool>,
}

/// Program list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramListParams {
    pub pagination: Pagination,
    pub filters: ProgramFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramFilters {
    pub search: Option<String>,
    pub department_id: Option<EntityId>,
    pub program_type: Option<ProgramType>,
}

/// Course list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseListParams {
    pub pagination: Pagination,
    pub filters: CourseFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseFilters {
    pub search: Option<String>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub semester_id: Option<EntityId>,
    pub status: Option<CourseStatus>,
    pub lecturer_id: Option<EntityId>,
}

/// Enrollment list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrollmentListParams {
    pub pagination: Pagination,
    pub filters: EnrollmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrollmentFilters {
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub status: Option<EnrollmentStatus>,
    pub semester_id: Option<EntityId>,
}

/// Faculty status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FacultyStatus {
    Active,
    Inactive,
    Suspended,
    Archived,
}

/// Program type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgramType {
    Degree,
    Diploma,
    Certificate,
    ShortCourse,
    Professional,
}

/// Account status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountStatus {
    Active,
    Inactive,
    Suspended,
    Closed,
    OnHold,
}

/// Academic standing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcademicStanding {
    GoodStanding,
    Probation,
    Suspension,
    Dismissal,
    Graduated,
}

/// Attendance status summary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttendanceStatusSummary {
    Excellent,
    Good,
    Satisfactory,
    BelowThreshold,
    Critical,
}

/// Course prerequisite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoursePrerequisite {
    pub course_id: EntityId,
    pub prerequisite_id: EntityId,
}

/// Lecturer course assignment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerCourseAssignment {
    pub id: EntityId,
    pub lecturer_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub role: AssignmentRole,
    pub is_primary: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Course module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseModule {
    pub id: EntityId,
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub order: u16,
    pub release_date: Option<chrono::DateTime<chrono::Utc>>,
    pub is_published: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Lesson
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: EntityId,
    pub module_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub order: u16,
    pub duration_minutes: Option<u32>,
    pub is_published: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Attendance status summary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttendanceStatusSummary {
    Excellent,
    Good,
    Satisfactory,
    BelowThreshold,
    Critical,
}