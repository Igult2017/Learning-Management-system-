//! Common types shared across the application layer

use domain::errors::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};

/// Re-export domain types for convenience
pub use domain::{
    AcademicEvent, AcademicTitle, AcademicYear, AcademicYearStatus, AccountStatus, Assignment,
    AssignmentRole, AssignmentStatus, AssignmentType, AttemptStatus, AttendanceRecord,
    AttendanceStatus, BankQuestion, CalendarEventType, Course, CourseAnnouncement, CourseCode,
    CourseEnrollment, CourseLevel, CourseModule, CoursePrerequisite, CourseStatus, CourseType,
    CreditHours, Deadline, DeadlineExtension, DeadlineExtensionStatus, DeadlineType, DegreeType,
    Department, DiscussionPost, DiscussionReaction, DiscussionStatus, DiscussionThread, Email,
    EmergencyContact, EmployeeNumber, EmploymentStatus as DomainEmploymentStatus, EnrollmentStatus,
    EntityId, Examination, ExaminationStatus, ExportFormat, Faculty, FacultyStatus, FeeStructure,
    FeeType, FileMetadata, FileType, Gender, Grade, GradeLetter, Invoice, LearningMaterial,
    Lecturer, LecturerCourseAssignment, Lesson, LessonProgress, MaterialType, Money, Notification,
    NotificationType, OfficeHours, PasswordHash, Payment, PaymentMethod, PaymentStatus,
    Percentage, PhoneNumber, Program, ProgramType, QuestionDifficulty, QuestionType, Quiz,
    QuizStatus, QuizType, ReactionType, Receipt, RegistrationNumber, ReminderSchedule,
    ResultApprovalStatus, Semester, SemesterType, Student, StudentAccount,
    StudentStatus, SubmissionStatus, TimeRange, User, UserRole, UserStatus,
};

/// Paginated result (application-specific generic wrapper)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: Pagination) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: pagination.page,
            per_page: pagination.per_page,
            total_pages,
        }
    }
}

/// Calendar parameters
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CalendarParams {
    pub start_date: chrono::DateTime<chrono::Utc>,
    pub end_date: chrono::DateTime<chrono::Utc>,
    pub course_ids: Vec<EntityId>,
    pub event_types: Vec<CalendarEventType>,
}

/// Attendance date range params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceDateRangeParams {
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
}

/// Stored File
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredFile {
    pub id: EntityId,
    pub file_name: String,
    pub file_path: String,
    pub file_size: u64,
    pub file_type: FileType,
    pub mime_type: String,
    pub uploaded_by: EntityId,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_public: bool,
    pub checksum: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}