//! Entity types for the domain model
//!
//! All entity definitions are in domain-area modules:
//! - traits - Core Entity and VersionedEntity traits
//! - user - User entity
//! - academic - Student, Course, Department, Faculty, Program, AcademicYear,
//!   Semester, Lecturer, CourseEnrollment, LecturerCourseAssignment
//! - assessment - Assignment, Examination, Quiz, and all question/attempt
//!   /answer/submission types, BankQuestion
//! - finance - Invoice, Payment, Receipt, FeeStructure, StudentAccount
//! - communication - Notification, CourseAnnouncement, Discussion types
//! - learning - CourseModule, Lesson, LearningMaterial, LessonProgress
//! - deadline - Deadline, DeadlineExtension, ReminderSchedule,
//!   AcademicEvent, AttendanceRecord
//! - question - Question, QuestionBank, QuestionBankQuestion
//! - audit - AuditLog, Grade

// Re-export all public items so existing imports continue to work
pub use crate::academic::*;
pub use crate::audit::*;
pub use crate::communication::*;
pub use crate::deadline::*;
pub use crate::finance::*;
pub use crate::learning::*;
pub use crate::question::*;
pub use crate::traits::*;
pub use crate::user::*;
