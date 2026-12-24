//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod entities;
pub mod enums;
pub mod errors;
pub mod events;
pub mod value_objects;

// Explicitly re-export entity types
pub use entities::{
    AcademicEvent, AcademicYear, Assignment, AssignmentAttachment, AssignmentSubmission,
    AttendanceRecord, AuditLog, BankQuestion, Course, CourseAnnouncement, CourseEnrollment,
    CourseModule, CoursePrerequisite, Deadline, DeadlineExtension, Department, DiscussionPost,
    DiscussionReaction, DiscussionThread, Entity, Examination, ExaminationAttempt,
    ExaminationQuestion, Faculty, FeeStructure, Grade, Invoice, LearningMaterial, Lecturer,
    LecturerCourseAssignment, Lesson, LessonProgress, Notification, Payment, Program, Quiz,
    QuizAnswer, QuizAttempt, QuizQuestion, Receipt, ReminderSchedule, Semester, Student,
    StudentAccount, StudentAnswer, SubmissionFile, User, VersionedEntity,
};

// Explicitly re-export enums
pub use enums::{
    AcademicStanding, AcademicTitle, AcademicYearStatus, AccountStatus, AssignmentRole,
    AssignmentStatus, AssignmentType, AttemptStatus, AttendanceStatus, CalendarEventType,
    CourseLevel, CourseStatus, CourseType, DeadlineExtensionStatus, DeadlineType, DegreeType,
    DiscussionSortBy, DiscussionStatus, EmploymentStatus, EnrollmentStatus, ExaminationStatus,
    ExportFormat, FacultyStatus, FeeType, FileType, LessonProgressStatus, MaterialType,
    NotificationType, PaymentMethod, PaymentStatus, ProgramType, QuestionDifficulty, QuestionType,
    QuizStatus, QuizType, ReactionType, ResultApprovalStatus, SemesterType, SubmissionStatus,
    UserRole, UserStatus,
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
