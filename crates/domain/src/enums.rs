use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, Display, EnumIter, EnumString};

/// User roles in the system
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum UserRole {
    SystemAdmin,
    CollegePrincipal,
    Registrar,
    HeadOfDepartment,
    Lecturer,
    Student,
    FinanceOfficer,
}

/// User account status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum UserStatus {
    Active,
    Inactive,
    Suspended,
    PendingVerification,
}

/// Faculty status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum FacultyStatus {
    Active,
    Inactive,
    Suspended,
    Archived,
}

/// Program type
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum ProgramType {
    Degree,
    Diploma,
    Certificate,
    ShortCourse,
    Professional,
}

/// Account status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AccountStatus {
    Active,
    Inactive,
    Suspended,
    Closed,
    OnHold,
}

/// Academic year status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AcademicYearStatus {
    Current,
    Upcoming,
    Completed,
}

/// Semester types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum SemesterType {
    Semester1,
    Semester2,
    Summer,
    Trimester1,
    Trimester2,
    Trimester3,
}

/// Student enrollment status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum EnrollmentStatus {
    Pending,
    Active,
    Dropped,
    Completed,
    Withdrawn,
    Suspended,
}

/// Course status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum CourseStatus {
    Draft,
    Published,
    Archived,
}

/// Assignment status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AssignmentStatus {
    Draft,
    Published,
    Closed,
}

/// Student submission status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum SubmissionStatus {
    Draft,
    Submitted,
    Late,
    Graded,
    Returned,
}

/// Examination status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum ExaminationStatus {
    Draft,
    Scheduled,
    Active,
    Completed,
    Cancelled,
}

/// Student examination attempt status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AttemptStatus {
    InProgress,
    Submitted,
    AutoSubmitted,
    Graded,
    Abandoned,
}

/// Quiz status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum QuizStatus {
    Draft,
    Published,
    Closed,
}

/// Quiz types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum QuizType {
    Formative,
    Summative,
    Practice,
    Diagnostic,
}

/// Question types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum QuestionType {
    MultipleChoice,
    TrueFalse,
    ShortAnswer,
    Essay,
    Matching,
    FillBlank,
}

/// Attendance status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AttendanceStatus {
    Present,
    Absent,
    Late,
    Excused,
}

/// Fee types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum FeeType {
    Tuition,
    Registration,
    Examination,
    Library,
    Laboratory,
    Hostel,
    Transport,
    Other,
}

/// Payment status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Completed,
    Failed,
    Refunded,
    Cancelled,
}

/// Notification types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum NotificationType {
    Info,
    Warning,
    Success,
    Error,
    DeadlineReminder,
    GradePublished,
    AssignmentDue,
    ExaminationReminder,
}

/// File types for storage
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum FileType {
    ProfileImage,
    CourseMaterial,
    LessonContent,
    VideoResource,
    AssignmentSubmission,
    ExaminationAttachment,
    Receipt,
    AcademicDocument,
    Other,
}

/// Calendar event types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum CalendarEventType {
    AssignmentDue,
    Examination,
    Quiz,
    Class,
    Holiday,
    Registration,
    PaymentDue,
    Meeting,
    Other,
}

/// Deadline extension status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum DeadlineExtensionStatus {
    Pending,
    Approved,
    Rejected,
    Expired,
}

/// Result approval status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum ResultApprovalStatus {
    Pending,
    Approved,
    Rejected,
    RequiresRevision,
}

/// Export format for grades and reports
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum ExportFormat {
    Csv,
    Excel,
    Pdf,
    Json,
}

/// Assignment types
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum AssignmentType {
    Essay,
    Report,
    Project,
    Presentation,
    Code,
    Other,
}

/// Discussion thread status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum DiscussionStatus {
    Open,
    Locked,
    Archived,
    Resolved,
}

/// Discussion thread sort options
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum DiscussionSortBy {
    Recent,
    Popular,
    Unanswered,
    MostReplies,
    MostViews,
}
