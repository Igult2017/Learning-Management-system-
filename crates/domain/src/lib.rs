//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod email;
pub mod entities;
pub mod enums;
pub mod errors;
pub mod events;
pub mod value_objects;

// Explicitly re-export entity types
pub use entities::{
    AcademicEvent, AcademicTitle, AcademicYear, Assignment, AssignmentAttachment, AssignmentRole,
    AssignmentSubmission, AttendanceRecord, AuditLog, BankQuestion, Course, CourseAnnouncement,
    CourseEnrollment, CourseLevel, CourseModule, CoursePrerequisite, CourseType, Deadline,
    DeadlineExtension, DeadlineType, DegreeType, Department, DiscussionPost, DiscussionReaction,
    DiscussionThread, EmergencyContact, EmploymentStatus, Examination, ExaminationAttempt,
    ExaminationQuestion, Faculty, FeeStructure, Gender, Invoice, LearningMaterial, Lecturer,
    LecturerCourseAssignment, Lesson, LessonProgress, MatchedPair, MaterialType, Notification,
    OfficeHourEntry, OfficeHours, Payment, PaymentMethod, Program, QuestionDifficulty,
    QuestionOption, Quiz, QuizAnswer, QuizAttempt, QuizQuestion, ReactionType, Receipt,
    ReminderSchedule, Semester, Student, StudentAccount, StudentAnswer, StudentStatus,
    SubmissionFile, User, WeekDay,
};

// Explicitly re-export enums
pub use enums::{
    AcademicStanding, AccountStatus, AssignmentStatus, AssignmentType, AttemptStatus,
    AttendanceStatus, CalendarEventType, CourseStatus, DeadlineExtensionStatus,
    DiscussionSortBy, EnrollmentStatus, ExportFormat, FacultyStatus, FileType,
    NotificationType, PaymentStatus, ProgramType, QuestionType, QuizStatus, QuizType,
    ReactionType, MaterialType, QuestionDifficulty,
    UserRole, UserStatus,
    Email,
};

// Explicitly re-export errors
pub use errors::*;

// Explicitly re-export events
pub use events::*;

// Explicitly re-export value objects (Pagination, Sort, SortDirection are defined in common.rs)
pub use value_objects::{
    EntityId,
    PasswordHash, PhoneNumber,
    UserRole, UserStatus,
    MaterialType,
    QuestionDifficulty,
};