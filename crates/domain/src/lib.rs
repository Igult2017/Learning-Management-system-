//! Domain layer - Core business entities, value objects, and domain events
//! This crate contains no external dependencies on frameworks or infrastructure

pub mod email;
pub mod entities;
pub mod enums;
pub mod errors;
pub mod events;
pub mod value_objects;

// Explicitly re-export all entity types to ensure visibility
pub use entities::{
    AcademicEvent, AcademicTitle, AcademicYear,\n    AcademicStanding,\n    AcademicStanding,\n    AcademicStanding,\n    AcademicStanding, Assignment, AssignmentAttachment, AssignmentRole,
    AssignmentSubmission, AttendanceRecord,\n    StoredFile,\n    StoredFile,\n    StoredFile, AuditLog, BankQuestion, Course, CourseAnnouncement,
    CourseEnrollment, CourseLevel, CourseModule, CoursePrerequisite, CourseType, Deadline,
    DeadlineExtension,\n    Book, BookCopy, BookLoan, DeadlineType, DegreeType, Department, DiscussionPost, DiscussionReaction,
    DiscussionThread, Email, EmploymentStatus, Examination, ExaminationAttempt,
    ExaminationQuestion, Faculty, FeeStructure, Gender, Invoice, LearningMaterial, Lecturer,
    LecturerCourseAssignment, Lesson, LessonProgress, MatchedPair, MaterialType, Notification,
    OfficeHourEntry, OfficeHours, Payment, PaymentMethod, Program, QuestionDifficulty,
    QuestionOption, Quiz, QuizAnswer, QuizAttempt, QuizQuestion, ReactionType, Receipt,
    ReminderSchedule, Semester, Student, StudentAccount, StudentAnswer, StudentStatus,
    SubmissionFile, User, WeekDay,
};

pub use enums::*;
pub use errors::*;
pub use events::*;
pub use value_objects::*;

















