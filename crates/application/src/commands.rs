//! Application Commands - Command pattern for write operations

use crate::services::*;
use crate::common::{
    EntityId,
    Percentage, Money, CourseCode, CreditHours, RegistrationNumber, EmployeeNumber,
    Email, PasswordHash, PhoneNumber,
    UserRole, UserStatus, EnrollmentStatus, AcademicYearStatus, SemesterType,
    CourseStatus, CourseType, CourseLevel, AssignmentStatus, SubmissionStatus,
    ExaminationStatus, AttemptStatus, QuizStatus, QuestionType, AttendanceStatus,
    FeeType, PaymentStatus, PaymentMethod, DeadlineType, NotificationType,
    FileType, QuizType, AssignmentType, DegreeType, EmploymentStatus,
    AcademicTitle, ResultApprovalStatus, GradeLetter, Grade,
    CalendarEventType, DeadlineExtensionStatus, QuestionDifficulty, MaterialType,
    LessonProgressStatus, AccountStatus, FacultyStatus, ProgramType,
};
use domain::{
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Re-export command types from services
pub use crate::services::auth::*;
pub use crate::services::student::*;
pub use crate::services::lecturer::*;
pub use crate::services::course::*;
pub use crate::services::assignment::*;
pub use crate::services::examination::*;
pub use crate::services::deadline::*;
pub use crate::services::grade::*;
pub use crate::services::attendance::*;
pub use crate::services::finance::*;
pub use crate::services::notification::*;
pub use crate::services::file::*;

/// Command bus for dispatching commands
#[async_trait]
pub trait CommandBus: Send + Sync {
    async fn dispatch<C, R>(&self, command: C) -> DomainResult<R>
    where
        C: Command<R> + Send + Sync,
        R: Send + Sync;
}

/// Command trait
#[async_trait]
pub trait Command<R>: Send + Sync {
    type Response = R;
}

/// Query trait for read operations
#[async_trait]
pub trait Query<R>: Send + Sync {
    type Response = R;
}

/// Query bus for dispatching queries
#[async_trait]
pub trait QueryBus: Send + Sync {
    async fn dispatch<Q, R>(&self, query: Q) -> DomainResult<R>
    where
        Q: Query<R> + Send + Sync,
        R: Send + Sync;
}

/// Command handlers
pub mod handlers {
    use super::*;
    use crate::services::*;

    // Auth command handlers would be implemented here
    // Each handler would implement CommandHandler<C, R>
    
    #[async_trait]
    pub trait CommandHandler<C, R>: Send + Sync
    where
        C: Command<R> + Send + Sync,
        R: Send + Sync,
    {
        async fn handle(&self, command: C) -> DomainResult<R>;
    }

    #[async_trait]
    pub trait QueryHandler<Q, R>: Send + Sync
    where
        Q: Query<R> + Send + Sync,
        R: Send + Sync,
    {
        async fn handle(&self, query: Q) -> DomainResult<R>;
    }
}

/// Command metadata for audit logging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandMetadata {
    pub command_id: EntityId,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub user_id: Option<EntityId>,
    pub correlation_id: Option<EntityId>,
    pub causation_id: Option<EntityId>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl Default for CommandMetadata {
    fn default() -> Self {
        Self {
            command_id: EntityId::new(),
            timestamp: chrono::Utc::now(),
            user_id: None,
            correlation_id: None,
            causation_id: None,
            ip_address: None,
            user_agent: None,
        }
    }
}

/// Wrapper for commands with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandEnvelope<C> {
    pub command: C,
    pub metadata: CommandMetadata,
}

impl<C> CommandEnvelope<C> {
    pub fn new(command: C, metadata: CommandMetadata) -> Self {
        Self { command, metadata }
    }
}

/// Result wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult<R> {
    pub success: bool,
    pub data: Option<R>,
    pub error: Option<String>,
    pub metadata: CommandMetadata,
}

impl<R> CommandResult<R> {
    pub fn success(data: R, metadata: CommandMetadata) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            metadata,
        }
    }

    pub fn failure(error: String, metadata: CommandMetadata) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
            metadata,
        }
    }
}