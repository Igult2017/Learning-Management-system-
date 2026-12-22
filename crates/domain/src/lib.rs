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

// Explicitly re-export enums (Sort/SortDirection come from value_objects)
pub use enums::{
    AssignmentStatus, AssignmentType, AttemptStatus, AttendanceStatus, AcademicYearStatus,
    CalendarEventType, CourseStatus, DeadlineExtensionStatus, DiscussionSortBy, EnrollmentStatus,
    ExportFormat, FacultyStatus, FileType, NotificationType, PaymentStatus, ProgramType,
    QuestionType, QuizStatus, QuizType, ResultApprovalStatus, SemesterType, SubmissionStatus,
    UserRole, UserStatus,
};

pub use errors::*;
pub use events::*;

// Explicitly re-export value objects (Sort/SortDirection live here, not in enums)
pub use value_objects::{
    CreditHours, Email, EntityId, FileMetadata, Filters, Grade, GradeLetter, Money, Pagination,
    PasswordHash, Percentage, PhoneNumber, RegistrationNumber, SemesterId, Sort, SortDirection,
    TimeRange,
};