//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod academic;
pub mod assessment;
pub mod audit;
pub mod communication;
pub mod deadline;
pub mod entities;
pub mod finance;
pub mod group_discussion;
pub mod learning;
pub mod question;
pub mod traits;
pub mod user;
pub mod enums;
pub mod errors;
pub mod events;
pub mod value_objects;
pub mod certificate;
pub mod blog;

// Re-export all entity types directly from their modules
pub use academic::*;
pub use assessment::*;
pub use audit::*;
pub use communication::*;
pub use deadline::*;
pub use entities::*;
pub use finance::*;
pub use group_discussion::*;
pub use learning::*;
pub use question::*;
pub use traits::*;
pub use user::*;
pub use certificate::*;
pub use blog::*;

// Explicitly re-export enums
pub use enums::{
    AcademicStanding, AcademicTitle, AcademicYearStatus, AccountStatus, AssignmentRole,
    AssignmentStatus, AssignmentType, AttemptStatus, AttendanceStatus, BlogPostStatus,
    CalendarEventType, CourseLevel, CourseStatus, CourseType, DeadlineExtensionStatus,
    DeadlineType, DegreeType, DiscussionSortBy, DiscussionStatus, EmploymentStatus,
    EnrollmentStatus, ExaminationStatus, ExportFormat, FacultyStatus, FeeType, FileType,
    GroupMemberRole, LatePenaltyType, ProgramType, QuestionDifficulty, QuestionType, QuizStatus,
    QuizType, ReactionType, ResultApprovalStatus, SemesterType, SubmissionStatus, UserRole,
    UserStatus,     LessonProgressStatus, MaterialType, NotificationType, PaymentMethod,
    PaymentStatus, CertificateStatus, ApplicationStatus, EnrollmentType,
};

// Explicitly re-export value objects
pub use value_objects::{
    CourseCode, CreditHours, Email, EmployeeNumber, EntityId, FileMetadata, GradeLetter, Money,
    PaginatedResult, Pagination, PasswordHash, Percentage, PhoneNumber, RegistrationNumber, Sort,
    SortDirection,
};

// Explicitly re-export errors
pub use errors::*;

// Explicitly re-export events
pub use events::*;
