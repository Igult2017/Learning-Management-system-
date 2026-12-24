//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod entities;
pub mod enums;
pub mod errors;
pub mod events;
pub mod value_objects;

// Explicitly re-export entity types
pub use entities::{
    AcademicEvent, AcademicYear, Assignment, AssignmentAttachment, AssignmentSubmission, AttendanceRecord,
    AuditLog, BankQuestion, Course, CourseAnnouncement, CourseEnrollment, CourseModule, CoursePrerequisite,
    Deadline, DeadlineExtension, Department, DiscussionPost, DiscussionReaction, DiscussionThread, Entity,
    Examination, ExaminationAttempt, ExaminationQuestion, Faculty, FeeStructure, Grade, Invoice, Lecturer,
    Lesson, LearningMaterial, LessonProgress, LecturerCourseAssignment, Notification, Payment, Program,
    Quiz, QuizAttempt, QuizQuestion, QuizAnswer, Receipt, Semester, Student, StudentAccount, StudentAnswer,
    SubmissionFile, User, VersionedEntity, ReminderSchedule,
};

// Explicitly re-export enums
pub use enums::{
    AccountStatus, AcademicStanding, AcademicTitle, AcademicYearStatus, AssignmentRole, AssignmentStatus, AssignmentType, AttemptStatus,
    AttendanceStatus, CalendarEventType, CourseLevel, CourseStatus, CourseType, DeadlineExtensionStatus,
    DeadlineType, DegreeType, DiscussionStatus, DiscussionSortBy, EmploymentStatus, EnrollmentStatus, ExportFormat,
    ExaminationStatus, FacultyStatus, FeeType, FileType, LessonProgressStatus, MaterialType, NotificationType,
    PaymentMethod, PaymentStatus, ProgramType, QuestionDifficulty, QuestionType, QuizStatus, QuizType,
    ReactionType, ResultApprovalStatus, SemesterType, SubmissionStatus, UserRole, UserStatus,
};

// Explicitly re-export value objects
pub use value_objects::{
    CourseCode, CreditHours, EmployeeNumber, EntityId, Email, FileMetadata, GradeLetter, Money,
    Pagination, PaginatedResult, PasswordHash, Percentage, PhoneNumber, RegistrationNumber, Sort,
    SortDirection,
};

// Explicitly re-export errors
pub use errors::*;

// Explicitly re-export events
pub use events::*;