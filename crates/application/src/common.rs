//! Common types shared across the application layer

use domain::{
    EntityId,
    User, UserRole, Email, PasswordHash, PhoneNumber,
    UserStatus, EnrollmentStatus,
    AcademicYearStatus,
    AcademicStanding,
    AccountStatus,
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
    AcademicTitle,
    ResultApprovalStatus,
    GradeLetter,
    Grade,
    CalendarEventType,
    DeadlineExtensionStatus,
    MaterialType,
    QuestionDifficulty,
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
    CoursePrerequisite,
    AttendanceStatusSummary,
    DiscussionThread,
    DiscussionPost,
    DiscussionReaction,
    DiscussionStatus,
    ReactionType,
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

/// Sort order
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum Sort {
    Asc,
    Desc,
}

/// Sort direction (ascending/descending)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Lesson progress status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum LessonProgressStatus {
    NotStarted,
    InProgress,
    Completed,
    Skipped,
}

/// Attendance status summary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Display, EnumIter, EnumString, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum AttendanceStatusSummary {
    Excellent,
    Good,
    Satisfactory,
    BelowThreshold,
    Critical,
}