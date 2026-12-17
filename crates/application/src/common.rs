//! Common types shared across the application layer

use domain::errors::{DomainError, DomainResult};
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
    LessonProgress,
    CourseAnnouncement,
    AssignmentRole,
    LecturerCourseAssignment,
    DeadlineExtension,
    BankQuestion,
    AcademicEvent,
    AttendanceRecord,
    FileMetadata,
    CoursePrerequisite,
    DiscussionThread,
    DiscussionPost,
    DiscussionReaction,
    DiscussionStatus,
    ReactionType,
    StudentStatus,
    Gender,
    EmergencyContact,
    OfficeHours,
    Deadline,
    AccountStatus,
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

/// Stored File
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredFile {
    pub id: EntityId,
    pub file_name: String,
    pub file_path: String,
    pub file_size: u64,
    pub file_type: FileType,
    pub mime_type: String,
    pub uploaded_by: EntityId,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_public: bool,
    pub checksum: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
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

/// Attendance status summary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttendanceStatusSummary {
    Excellent,
    Good,
    Satisfactory,
    BelowThreshold,
    Critical,
}

/// Thread sort options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreadSort {
    Recent,
    Popular,
    Unanswered,
    MostReplies,
    MostViews,
}

/// Academic Standing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcademicStanding {
    GoodStanding,
    Probation,
    Suspension,
    Dismissal,
    Graduated,
}

/// Post sort options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PostSort {
    Chronological,
    OldestFirst,
    MostLiked,
    MostReplies,
}

/// Discussion Thread list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadListParams {
    pub pagination: Pagination,
    pub filters: ThreadFilters,
    pub sort: Option<ThreadSort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadFilters {
    pub status: Option<DiscussionStatus>,
    pub author_id: Option<EntityId>,
    pub is_pinned: Option<bool>,
    pub is_locked: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Post list params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostListParams {
    pub pagination: Pagination,
    pub filters: PostFilters,
    pub sort: Option<PostSort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostFilters {
    pub author_id: Option<EntityId>,
    pub is_solution: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Thread search params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThreadSearchParams {
    pub pagination: Pagination,
    pub query: String,
    pub course_id: Option<EntityId>,
    pub author_id: Option<EntityId>,
    pub status: Option<DiscussionStatus>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Post search params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostSearchParams {
    pub pagination: Pagination,
    pub query: String,
    pub thread_id: Option<EntityId>,
    pub author_id: Option<EntityId>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Command to create a discussion thread
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateThreadCommand {
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: String,
    pub is_anonymous_allowed: bool,
}

/// Command to update a discussion thread
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateThreadCommand {
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_pinned: Option<bool>,
    pub is_anonymous_allowed: Option<bool>,
}

/// Command to create a discussion post
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePostCommand {
    pub thread_id: EntityId,
    pub author_id: EntityId,
    pub content: String,
    pub parent_id: Option<EntityId>,
}

/// Command to update a discussion post
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdatePostCommand {
    pub content: Option<String>,
}

/// Transcript
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Transcript {
    pub student_id: EntityId,
    pub courses: Vec<CourseGrade>,
    pub gpa: f32,
    pub total_credits: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseGrade {
    pub course_id: EntityId,
    pub course_code: String,
    pub course_name: String,
    pub credits: u32,
    pub grade: GradeLetter,
    pub semester: String,
}

/// Student Progress
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentProgress {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub completed_lessons: u32,
    pub total_lessons: u32,
    pub progress_percentage: f32,
    pub last_accessed: Option<chrono::DateTime<chrono::Utc>>,
}

/// Student Grade
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentGrade {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub grade: GradeLetter,
    pub score: f32,
    pub graded_at: chrono::DateTime<chrono::Utc>,
    pub graded_by: EntityId,
}

/// Deadline Info
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineInfo {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub due_date: chrono::DateTime<chrono::Utc>,
    pub deadline_type: DeadlineType,
    pub course_id: Option<EntityId>,
    pub is_completed: bool,
}

/// Academic Calendar
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AcademicCalendar {
    pub events: Vec<AcademicEvent>,
    pub academic_year_id: EntityId,
    pub semester_id: Option<EntityId>,
}

/// Course Details
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseDetails {
    pub course: Course,
    pub modules: Vec<CourseModule>,
    pub lecturer: Option<Lecturer>,
    pub enrollments: u32,
    pub announcements: Vec<CourseAnnouncement>,
}

/// Lesson Content
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LessonContent {
    pub lesson: Lesson,
    pub materials: Vec<LearningMaterial>,
    pub progress: Option<LessonProgress>,
}

/// Lesson With Content
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LessonWithContent {
    pub lesson: Lesson,
    pub content: String,
    pub materials: Vec<LearningMaterial>,
}

/// Quiz Status Info
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizStatusInfo {
    pub quiz_id: EntityId,
    pub status: QuizStatus,
    pub attempts_count: u32,
    pub best_score: Option<f32>,
    pub last_attempt: Option<chrono::DateTime<chrono::Utc>>,
}

/// Quiz Question
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizQuestion {
    pub id: EntityId,
    pub quiz_id: EntityId,
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOption>,
    pub correct_answer: String,
    pub points: u32,
    pub order: u32,
}

/// Quiz Attempt
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttempt {
    pub id: EntityId,
    pub quiz_id: EntityId,
    pub student_id: EntityId,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub score: Option<f32>,
    pub status: AttemptStatus,
    pub answers: Vec<QuizAnswer>,
}

/// Quiz Answer
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAnswer {
    pub question_id: EntityId,
    pub answer_text: String,
    pub is_correct: bool,
    pub points_earned: u32,
}

/// Question Option
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionOption {
    pub id: EntityId,
    pub question_id: EntityId,
    pub option_text: String,
    pub is_correct: bool,
    pub order: u32,
}

/// Grade Calculation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GradeCalculation {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub components: Vec<GradeComponent>,
    pub final_grade: GradeLetter,
    pub final_score: f32,
    pub calculated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GradeComponent {
    pub name: String,
    pub weight: f32,
    pub score: f32,
    pub max_score: f32,
}

/// Update Grade Command
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateGradeCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub grade: GradeLetter,
    pub score: f32,
    pub feedback: Option<String>,
}

/// Grade Distribution
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GradeDistribution {
    pub course_id: EntityId,
    pub distribution: std::collections::HashMap<GradeLetter, u32>,
    pub average_score: f32,
    pub median_score: f32,
    pub std_deviation: f32,
}

/// Class Statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClassStatistics {
    pub course_id: EntityId,
    pub total_students: u32,
    pub average_grade: f32,
    pub pass_rate: f32,
    pub grade_distribution: GradeDistribution,
}

/// Result Approval
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResultApproval {
    pub id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub status: ResultApprovalStatus,
    pub approved_by: Option<EntityId>,
    pub approved_at: Option<chrono::DateTime<chrono::Utc>>,
    pub notes: Option<String>,
}

/// Grading Scheme Validation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GradingSchemeValidation {
    pub course_id: EntityId,
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Attendance Summary
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceSummary {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub total_sessions: u32,
    pub attended_sessions: u32,
    pub absent_sessions: u32,
    pub late_sessions: u32,
    pub excused_sessions: u32,
    pub attendance_rate: f32,
}

/// Course Attendance Summary
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseAttendanceSummary {
    pub course_id: EntityId,
    pub total_students: u32,
    pub average_attendance_rate: f32,
    pub summaries: Vec<AttendanceSummary>,
}

/// Bulk Attendance Record
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BulkAttendanceRecord {
    pub course_id: EntityId,
    pub session_date: chrono::NaiveDate,
    pub records: Vec<AttendanceRecord>,
}

/// Upload URL Response
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UploadUrlResponse {
    pub upload_url: String,
    pub file_id: EntityId,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// File Usage Stats
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileUsageStats {
    pub total_files: u64,
    pub total_size_bytes: u64,
    pub by_type: std::collections::HashMap<FileType, u64>,
}

/// Faculty With Departments
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyWithDepartments {
    pub faculty: Faculty,
    pub departments: Vec<Department>,
}

/// Department With Head
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentWithHead {
    pub department: Department,
    pub head: Option<Lecturer>,
}

/// Program With Details
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramWithDetails {
    pub program: Program,
    pub department: Department,
    pub faculty: Faculty,
    pub courses: Vec<Course>,
}

/// Announcement List Params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnnouncementListParams {
    pub pagination: Pagination,
    pub filters: AnnouncementFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AnnouncementFilters {
    pub course_id: Option<EntityId>,
    pub author_id: Option<EntityId>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Create Academic Event Command
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateAcademicEventCommand {
    pub title: String,
    pub description: Option<String>,
    pub event_type: CalendarEventType,
    pub start_date: chrono::DateTime<chrono::Utc>,
    pub end_date: chrono::DateTime<chrono::Utc>,
    pub course_ids: Vec<EntityId>,
    pub is_all_day: bool,
}

/// Update Academic Event Command
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateAcademicEventCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub event_type: Option<CalendarEventType>,
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    pub course_ids: Option<Vec<EntityId>>,
    pub is_all_day: Option<bool>,
}