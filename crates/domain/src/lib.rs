//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod entities;
pub mod value_objects;
pub mod enums;
pub mod errors;
pub mod events;

// Explicitly re-export all entity types to ensure visibility
pub use entities::{
    User, Student, Gender, EmergencyContact, StudentStatus,
    Lecturer, AcademicTitle, EmploymentStatus, OfficeHours, OfficeHourEntry, WeekDay,
    Faculty, Department, Program, DegreeType,
    AcademicYear, Semester,
    Course, CourseType, CourseLevel, CoursePrerequisite, CourseEnrollment, LecturerCourseAssignment, AssignmentRole,
    CourseModule, Lesson, LearningMaterial, MaterialType, LessonProgress, CourseAnnouncement,
    Assignment, AssignmentAttachment, AssignmentSubmission, SubmissionFile,
    Examination, ExaminationQuestion, QuestionOption, ExaminationAttempt, StudentAnswer, MatchedPair,
    Quiz, QuizQuestion, QuizAttempt, QuizAnswer,
    Deadline, DeadlineType, ReminderSchedule, DeadlineExtension,
    AttendanceRecord,
    Notification,
    FeeStructure, StudentAccount, Invoice, Payment, PaymentMethod, Receipt,
    AuditLog,
    AcademicEvent,
    BankQuestion, QuestionDifficulty,
    DiscussionThread, DiscussionPost, DiscussionReaction, ReactionType,
};

pub use value_objects::*;
pub use enums::*;
pub use errors::*;
pub use events::*;