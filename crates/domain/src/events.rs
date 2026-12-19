use crate::{
    entities::{AssignmentRole, DeadlineType},
    enums::*,
    value_objects::*,
    EntityId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Domain events for event-driven architecture
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type", content = "payload")]
pub enum DomainEvent {
    // User events
    UserCreated(UserCreatedEvent),
    UserUpdated(UserUpdatedEvent),
    UserDeleted(UserDeletedEvent),
    UserLoggedIn(UserLoggedInEvent),
    UserLoggedOut(UserLoggedOutEvent),
    UserPasswordChanged(UserPasswordChangedEvent),
    UserRoleChanged(UserRoleChangedEvent),
    UserStatusChanged(UserStatusChangedEvent),

    // Student events
    StudentCreated(StudentCreatedEvent),
    StudentUpdated(StudentUpdatedEvent),
    StudentEnrolled(StudentEnrolledEvent),
    StudentDropped(StudentDroppedEvent),
    StudentGraduated(StudentGraduatedEvent),

    // Lecturer events
    LecturerCreated(LecturerCreatedEvent),
    LecturerAssigned(LecturerAssignedEvent),
    LecturerUnassigned(LecturerUnassignedEvent),

    // Academic events
    DepartmentCreated(DepartmentCreatedEvent),
    ProgramCreated(ProgramCreatedEvent),
    AcademicYearCreated(AcademicYearCreatedEvent),
    SemesterCreated(SemesterCreatedEvent),
    CourseCreated(CourseCreatedEvent),
    CourseUpdated(CourseUpdatedEvent),
    CoursePublished(CoursePublishedEvent),

    // Enrollment events
    StudentEnrolledInCourse(StudentEnrolledInCourseEvent),
    StudentDroppedFromCourse(StudentDroppedFromCourseEvent),
    EnrollmentStatusChanged(EnrollmentStatusChangedEvent),

    // Assignment events
    AssignmentCreated(AssignmentCreatedEvent),
    AssignmentPublished(AssignmentPublishedEvent),
    AssignmentSubmitted(AssignmentSubmittedEvent),
    AssignmentGraded(AssignmentGradedEvent),
    AssignmentDeadlineExtended(AssignmentDeadlineExtendedEvent),

    // Examination events
    ExaminationCreated(ExaminationCreatedEvent),
    ExaminationPublished(ExaminationPublishedEvent),
    ExaminationAttemptStarted(ExaminationAttemptStartedEvent),
    ExaminationAttemptSubmitted(ExaminationAttemptSubmittedEvent),
    ExaminationAutoSubmitted(ExaminationAutoSubmittedEvent),
    ExaminationGraded(ExaminationGradedEvent),

    // Quiz events
    QuizCreated(QuizCreatedEvent),
    QuizPublished(QuizPublishedEvent),
    QuizAttemptStarted(QuizAttemptStartedEvent),
    QuizAttemptSubmitted(QuizAttemptSubmittedEvent),
    QuizGraded(QuizGradedEvent),

    // Deadline events
    DeadlineCreated(DeadlineCreatedEvent),
    DeadlineApproaching(DeadlineApproachingEvent),
    DeadlinePassed(DeadlinePassedEvent),
    DeadlineExtended(DeadlineExtendedEvent),

    // Grade events
    GradePublished(GradePublishedEvent),
    GradeUpdated(GradeUpdatedEvent),
    ResultApproved(ResultApprovedEvent),

    // Attendance events
    AttendanceRecorded(AttendanceRecordedEvent),
    AttendanceThresholdBreached(AttendanceThresholdBreachedEvent),

    // Finance events
    InvoiceGenerated(InvoiceGeneratedEvent),
    PaymentReceived(PaymentReceivedEvent),
    FeeWaiverApplied(FeeWaiverAppliedEvent),

    // Notification events
    NotificationSent(NotificationSentEvent),

    // File events
    FileUploaded(FileUploadedEvent),
    FileDeleted(FileDeletedEvent),

    // Audit events
    AuditLogCreated(AuditLogCreatedEvent),
}

/// Common event metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    pub event_id: EntityId,
    pub timestamp: DateTime<Utc>,
    pub correlation_id: Option<EntityId>,
    pub causation_id: Option<EntityId>,
    pub user_id: Option<EntityId>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl Default for EventMetadata {
    fn default() -> Self {
        Self {
            event_id: EntityId::new(),
            timestamp: Utc::now(),
            correlation_id: None,
            causation_id: None,
            user_id: None,
            ip_address: None,
            user_agent: None,
        }
    }
}

// Event payloads
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreatedEvent {
    pub user_id: EntityId,
    pub email: Email,
    pub role: UserRole,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserUpdatedEvent {
    pub user_id: EntityId,
    pub changes: HashMap<String, serde_json::Value>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDeletedEvent {
    pub user_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLoggedInEvent {
    pub user_id: EntityId,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLoggedOutEvent {
    pub user_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPasswordChangedEvent {
    pub user_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRoleChangedEvent {
    pub user_id: EntityId,
    pub old_role: UserRole,
    pub new_role: UserRole,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStatusChangedEvent {
    pub user_id: EntityId,
    pub old_status: UserStatus,
    pub new_status: UserStatus,
    pub metadata: EventMetadata,
}

// Student events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentCreatedEvent {
    pub student_id: EntityId,
    pub user_id: EntityId,
    pub registration_number: RegistrationNumber,
    pub program_id: Option<EntityId>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentUpdatedEvent {
    pub student_id: EntityId,
    pub changes: HashMap<String, serde_json::Value>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentEnrolledEvent {
    pub student_id: EntityId,
    pub program_id: EntityId,
    pub academic_year_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentDroppedEvent {
    pub student_id: EntityId,
    pub reason: String,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentGraduatedEvent {
    pub student_id: EntityId,
    pub graduation_date: chrono::NaiveDate,
    pub metadata: EventMetadata,
}

// Lecturer events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerCreatedEvent {
    pub lecturer_id: EntityId,
    pub user_id: EntityId,
    pub employee_number: EmployeeNumber,
    pub department_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerAssignedEvent {
    pub lecturer_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub role: AssignmentRole,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerUnassignedEvent {
    pub lecturer_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub metadata: EventMetadata,
}

// Academic events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentCreatedEvent {
    pub department_id: EntityId,
    pub faculty_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramCreatedEvent {
    pub program_id: EntityId,
    pub department_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicYearCreatedEvent {
    pub academic_year_id: EntityId,
    pub name: String,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemesterCreatedEvent {
    pub semester_id: EntityId,
    pub academic_year_id: EntityId,
    pub semester_type: SemesterType,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseCreatedEvent {
    pub course_id: EntityId,
    pub program_id: EntityId,
    pub code: CourseCode,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseUpdatedEvent {
    pub course_id: EntityId,
    pub changes: HashMap<String, serde_json::Value>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoursePublishedEvent {
    pub course_id: EntityId,
    pub metadata: EventMetadata,
}

// Enrollment events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentEnrolledInCourseEvent {
    pub enrollment_id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentDroppedFromCourseEvent {
    pub enrollment_id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub reason: String,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrollmentStatusChangedEvent {
    pub enrollment_id: EntityId,
    pub old_status: EnrollmentStatus,
    pub new_status: EnrollmentStatus,
    pub metadata: EventMetadata,
}

// Assignment events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentCreatedEvent {
    pub assignment_id: EntityId,
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub due_date: chrono::DateTime<chrono::Utc>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentPublishedEvent {
    pub assignment_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentSubmittedEvent {
    pub submission_id: EntityId,
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub is_late: bool,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentGradedEvent {
    pub submission_id: EntityId,
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub score: u16,
    pub graded_by: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentDeadlineExtendedEvent {
    pub assignment_id: EntityId,
    pub old_due_date: chrono::DateTime<chrono::Utc>,
    pub new_due_date: chrono::DateTime<chrono::Utc>,
    pub extension_id: EntityId,
    pub metadata: EventMetadata,
}

// Examination events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationCreatedEvent {
    pub examination_id: EntityId,
    pub course_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationPublishedEvent {
    pub examination_id: EntityId,
    pub available_from: chrono::DateTime<chrono::Utc>,
    pub available_until: chrono::DateTime<chrono::Utc>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationAttemptStartedEvent {
    pub attempt_id: EntityId,
    pub examination_id: EntityId,
    pub student_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationAttemptSubmittedEvent {
    pub attempt_id: EntityId,
    pub examination_id: EntityId,
    pub student_id: EntityId,
    pub score: Option<u16>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationAutoSubmittedEvent {
    pub attempt_id: EntityId,
    pub examination_id: EntityId,
    pub student_id: EntityId,
    pub reason: String,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationGradedEvent {
    pub attempt_id: EntityId,
    pub examination_id: EntityId,
    pub student_id: EntityId,
    pub score: u16,
    pub graded_by: EntityId,
    pub metadata: EventMetadata,
}

// Quiz events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizCreatedEvent {
    pub quiz_id: EntityId,
    pub course_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizPublishedEvent {
    pub quiz_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizAttemptStartedEvent {
    pub attempt_id: EntityId,
    pub quiz_id: EntityId,
    pub student_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizAttemptSubmittedEvent {
    pub attempt_id: EntityId,
    pub quiz_id: EntityId,
    pub student_id: EntityId,
    pub score: Option<u16>,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizGradedEvent {
    pub attempt_id: EntityId,
    pub quiz_id: EntityId,
    pub student_id: EntityId,
    pub score: u16,
    pub metadata: EventMetadata,
}

// Deadline events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineCreatedEvent {
    pub deadline_id: EntityId,
    pub due_date: chrono::DateTime<chrono::Utc>,
    pub deadline_type: DeadlineType,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineApproachingEvent {
    pub deadline_id: EntityId,
    pub due_date: chrono::DateTime<chrono::Utc>,
    pub minutes_until: u32,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlinePassedEvent {
    pub deadline_id: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineExtendedEvent {
    pub extension_id: EntityId,
    pub deadline_id: EntityId,
    pub new_due_date: chrono::DateTime<chrono::Utc>,
    pub metadata: EventMetadata,
}

// Grade events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradePublishedEvent {
    pub submission_id: EntityId,
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub score: u16,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradeUpdatedEvent {
    pub submission_id: EntityId,
    pub old_score: u16,
    pub new_score: u16,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultApprovedEvent {
    pub result_id: EntityId,
    pub approved_by: EntityId,
    pub metadata: EventMetadata,
}

// Attendance events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecordedEvent {
    pub attendance_id: EntityId,
    pub course_id: EntityId,
    pub student_id: EntityId,
    pub status: crate::enums::AttendanceStatus,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceThresholdBreachedEvent {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub attendance_percentage: f32,
    pub threshold: f32,
    pub metadata: EventMetadata,
}

// Finance events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceGeneratedEvent {
    pub invoice_id: EntityId,
    pub student_id: EntityId,
    pub amount: Money,
    pub due_date: chrono::NaiveDate,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentReceivedEvent {
    pub payment_id: EntityId,
    pub invoice_id: EntityId,
    pub student_id: EntityId,
    pub amount: Money,
    pub method: crate::entities::PaymentMethod,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeWaiverAppliedEvent {
    pub student_id: EntityId,
    pub fee_type: FeeType,
    pub amount: Money,
    pub approved_by: EntityId,
    pub metadata: EventMetadata,
}

// Notification events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSentEvent {
    pub notification_id: EntityId,
    pub user_id: EntityId,
    pub notification_type: NotificationType,
    pub title: String,
    pub metadata: EventMetadata,
}

// File events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileUploadedEvent {
    pub file_id: EntityId,
    pub file_name: String,
    pub file_type: FileType,
    pub size_bytes: u64,
    pub uploaded_by: EntityId,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDeletedEvent {
    pub file_id: EntityId,
    pub deleted_by: EntityId,
    pub metadata: EventMetadata,
}

// Audit events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogCreatedEvent {
    pub audit_id: EntityId,
    pub user_id: Option<EntityId>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<EntityId>,
    pub metadata: EventMetadata,
}

/// Event publisher trait
#[async_trait::async_trait]
pub trait EventPublisher: Send + Sync {
    async fn publish(&self, event: DomainEvent) -> Result<(), crate::errors::DomainError>;
    async fn publish_batch(
        &self,
        events: Vec<DomainEvent>,
    ) -> Result<(), crate::errors::DomainError>;
}

/// Event handler trait
#[async_trait::async_trait]
pub trait EventHandler: Send + Sync {
    async fn handle(&self, event: &DomainEvent) -> Result<(), crate::errors::DomainError>;
}

/// Event bus for managing event subscriptions
pub struct EventBus {
    handlers: std::sync::Arc<std::sync::RwLock<HashMap<String, Vec<Box<dyn EventHandler>>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: std::sync::Arc::new(std::sync::RwLock::new(HashMap::new())),
        }
    }

    pub async fn subscribe(&self, event_type: &str, handler: Box<dyn EventHandler>) {
        let mut handlers = self.handlers.write().expect("Failed to acquire write lock");
        handlers
            .entry(event_type.to_string())
            .or_default()
            .push(handler);
    }

    pub async fn publish(&self, event: DomainEvent) -> Result<(), crate::errors::DomainError> {
        let event_type = match &event {
            DomainEvent::UserCreated(_) => "UserCreated",
            DomainEvent::UserUpdated(_) => "UserUpdated",
            // ... add all event types
            _ => "Unknown",
        };

        let handlers = self.handlers.read().expect("Failed to acquire read lock");
        if let Some(handlers) = handlers.get(event_type) {
            for handler in handlers {
                handler.handle(&event).await?;
            }
        }
        Ok(())
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
