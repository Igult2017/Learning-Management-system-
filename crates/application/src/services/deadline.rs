//! Deadline and Scheduling Services

use crate::common::{
    EntityId, Percentage, Pagination, Sort, TimeRange, PaginatedResult, CalendarParams, CalendarEventType, DeadlineListParams, DeadlineFilters, ExtensionListParams, ExtensionFilters,
    DeadlineInfo, DeadlineExtension, AcademicCalendar, AcademicEvent,
    CreateAcademicEventCommand, UpdateAcademicEventCommand,
};
use domain::{
    Deadline, DeadlineType, ReminderSchedule, DeadlineExtensionStatus,
};
use domain::errors::{DomainError, DomainResult};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc, NaiveDate};

/// Deadline Service
#[async_trait]
pub trait DeadlineService: Send + Sync {
    async fn create_deadline(&self, cmd: CreateDeadlineCommand) -> DomainResult<Deadline>;
    async fn get_deadline(&self, id: EntityId) -> DomainResult<Deadline>;
    async fn update_deadline(&self, id: EntityId, cmd: UpdateDeadlineCommand) -> DomainResult<Deadline>;
    async fn delete_deadline(&self, id: EntityId) -> DomainResult<()>;
    async fn list_deadlines(&self, params: DeadlineListParams) -> DomainResult<PaginatedResult<Deadline>>;
    async fn get_upcoming_deadlines(&self, student_id: EntityId, days: u32) -> DomainResult<Vec<DeadlineInfo>>;
    async fn get_course_deadlines(&self, course_id: EntityId) -> DomainResult<Vec<DeadlineInfo>>;
    async fn request_extension(&self, cmd: RequestExtensionCommand) -> DomainResult<DeadlineExtension>;
    async fn approve_extension(&self, extension_id: EntityId, approved_by: EntityId) -> DomainResult<DeadlineExtension>;
    async fn reject_extension(&self, extension_id: EntityId, rejected_by: EntityId, reason: String) -> DomainResult<DeadlineExtension>;
    async fn get_pending_extensions(&self, course_id: Option<EntityId>) -> DomainResult<Vec<DeadlineExtension>>;
    async fn process_reminders(&self) -> DomainResult<u32>;
    async fn sync_deadlines_from_assignments(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn sync_deadlines_from_examinations(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn sync_deadlines_from_quizzes(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn get_academic_calendar(&self, params: CalendarParams) -> DomainResult<AcademicCalendar>;
}

/// Calendar Service
#[async_trait]
pub trait CalendarService: Send + Sync {
    async fn get_student_calendar(&self, student_id: EntityId, params: CalendarParams) -> DomainResult<AcademicCalendar>;
    async fn get_lecturer_calendar(&self, lecturer_id: EntityId, params: CalendarParams) -> DomainResult<AcademicCalendar>;
    async fn get_course_calendar(&self, course_id: EntityId, params: CalendarParams) -> DomainResult<AcademicCalendar>;
    async fn add_academic_event(&self, cmd: CreateAcademicEventCommand) -> DomainResult<AcademicEvent>;
    async fn update_academic_event(&self, id: EntityId, cmd: UpdateAcademicEventCommand) -> DomainResult<AcademicEvent>;
    async fn delete_academic_event(&self, id: EntityId) -> DomainResult<()>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateDeadlineCommand {
    pub title: String,
    pub description: Option<String>,
    pub deadline_type: DeadlineType,
    pub course_id: Option<EntityId>,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub due_date: DateTime<Utc>,
    pub reminder_schedule: Vec<ReminderSchedule>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateDeadlineCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub reminder_schedule: Option<Vec<ReminderSchedule>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RequestExtensionCommand {
    pub deadline_id: EntityId,
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub requested_by: EntityId,
    pub new_due_date: DateTime<Utc>,
    pub reason: String,
}