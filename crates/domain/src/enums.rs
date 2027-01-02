//! Domain enums - shared enum types across the application

use serde::{Deserialize, Serialize};
use strum::{AsRefStr, Display, EnumIter, EnumString};

/// User role in the system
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
    Student,
    Lecturer,
    Faculty,
    Admin,
    SuperAdmin,
    SystemAdmin,
    CollegePrincipal,
    Registrar,
    HeadOfDepartment,
    FinanceOfficer,
    Worker,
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
    Retired,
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
    Undergraduate,
    Graduate,
    Diploma,
    Certificate,
}

/// Account status for student accounts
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
    Frozen,
    Closed,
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
    Draft,
    Active,
    Completed,
    Archived,
}

/// Semester type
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
    Fall,
    Spring,
    Summer,
}

/// Enrollment status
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
    Enrolled,
    Dropped,
    Graduated,
    Withdrawn,
    Completed,
}

/// Application status - tracks a student's course application through the enrollment workflow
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
pub enum ApplicationStatus {
    Submitted,
    UnderReview,
    Approved,
    Rejected,
    PaymentPending,
    PaymentProcessing,
    PaymentFailed,
    PaymentExpired,
    Enrolled,
    Waitlisted,
    Cancelled,
}

/// Enrollment type - whether a course is free or paid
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
pub enum EnrollmentType {
    Free,
    Paid,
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
    Suspended,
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
    Graded,
    Overdue,
}

/// Submission status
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
    Submitted,
    Graded,
    Returned,
    Late,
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
    Scheduled,
    InProgress,
    Completed,
    Cancelled,
}

/// Attempt status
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
    Graded,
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
    InProgress,
    Completed,
    Archived,
}

/// Quiz type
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
    MultipleChoice,
    TrueFalse,
    ShortAnswer,
    Essay,
}

/// Question type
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
    Excused,
    Late,
}

/// Fee type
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
    Lab,
    Library,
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
    Paid,
    Failed,
    Refunded,
}

/// Notification type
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
    Assignment,
    Examination,
    Grade,
    Announcement,
    Reminder,
    DeadlineReminder,
    Reply,
    DirectMessage,
}

/// Certificate status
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
pub enum CertificateStatus {
    Issued,
    Revoked,
    Expired,
}

/// File type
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
pub enum FileType {
    Pdf,
    Doc,
    Docx,
    Xls,
    Xlsx,
    Ppt,
    Pptx,
    Jpg,
    Jpeg,
    Png,
    Gif,
    Zip,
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

/// Calendar event type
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
    Exam,
    Assignment,
    Holiday,
    Break,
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
}

/// Export format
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
}

/// Assignment type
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
    Homework,
    Quiz,
    Exam,
    Project,
    Other,
}

/// Discussion status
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

/// Sort order for lists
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
pub enum Sort {
    Asc,
    Desc,
}

/// Sort direction (ascending/descending)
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
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Lecturer assignment role in a course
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
pub enum AssignmentRole {
    Primary,
    Assistant,
    Guest,
}

/// Deadline type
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
pub enum DeadlineType {
    Assignment,
    Exam,
    Examination,
    Quiz,
    Project,
    Payment,
    Other,
}

/// Payment method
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
pub enum PaymentMethod {
    CreditCard,
    BankTransfer,
    Cash,
    Check,
    MobileMoney,
}

/// Academic standing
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
pub enum AcademicStanding {
    GoodStanding,
    Probation,
    Suspended,
    Dismissed,
}

/// Degree type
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
pub enum DegreeType {
    Bachelor,
    Master,
    Doctorate,
    Diploma,
    Certificate,
}

/// Material type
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
pub enum MaterialType {
    Book,
    Article,
    Video,
    Document,
    Link,
    Other,
}

/// Question difficulty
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
pub enum QuestionDifficulty {
    Easy,
    Medium,
    Hard,
}

/// Reaction type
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
pub enum ReactionType {
    Like,
    Love,
    Insightful,
    Funny,
}

/// Course level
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
pub enum CourseLevel {
    Freshman,
    Sophomore,
    Junior,
    Senior,
    Graduate,
}

/// Academic title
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
pub enum AcademicTitle {
    Lecturer,
    SeniorLecturer,
    AssistantProfessor,
    AssociateProfessor,
    Professor,
}

/// Lesson progress status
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
pub enum LessonProgressStatus {
    NotStarted,
    InProgress,
    Completed,
}

/// Course type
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
pub enum CourseType {
    Core,
    Elective,
    Optional,
}

/// Employment status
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
pub enum EmploymentStatus {
    FullTime,
    PartTime,
    Contract,
    Adjunct,
    Visiting,
}

/// Group member role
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
pub enum GroupMemberRole {
    Member,
    Leader,
    Moderator,
}

/// Late penalty type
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
pub enum LatePenaltyType {
    PointsPerDay,
    PercentagePerDay,
    FlatAmount,
}

/// Blog post status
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
pub enum BlogPostStatus {
    Draft,
    Published,
    Archived,
}
