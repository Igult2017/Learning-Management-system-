//! Deadline and Scheduling Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};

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

/// Calendar Service
#[async_trait]
pub trait CalendarService: Send + Sync {
    async fn get_student_calendar(&self, student_id: EntityId, params: CalendarParams) -> DomainResult<AcademicCalendar>;
    async fn get_lecturer_calendar(&self, lecturer_id: EntityId, params: CalendarParams) -> DomainResult<AcademicCalendar>;
    async fn get_course_calendar(&self, course_id: EntityId, params: CalendarParams) -> DomainResult<AcademicCalendar>;
    async fn add_academic_event(&self, cmd: CreateAcademicEventCommand) -> DomainResult<AcademicEvent>;
    async fn update_academic_event(&self, id: EntityId, cmd: UpdateAcademicEventCommand) -> DomainResult<AcademicEvent>;
    async fn delete_academic_event(&self, id: EntityId) -> DomainResult<()>;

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
pub struct DeadlineListParams {
    pub pagination: Pagination,
    pub filters: DeadlineFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeadlineFilters {
    pub deadline_type: Option<DeadlineType>,
    pub course_id: Option<EntityId>,
    pub is_active: Option<bool>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CalendarParams {
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub course_ids: Vec<EntityId>,
    pub event_types: Vec<CalendarEventType>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAcademicEventCommand {
    pub title: String,
    pub description: Option<String>,
    pub event_type: CalendarEventType,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub course_id: Option<EntityId>,
    pub is_all_day: bool,
    pub location: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAcademicEventCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub is_all_day: Option<bool>,
    pub location: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CalendarEventType {
    AssignmentDue,
    Examination,
    Quiz,
    Class,
    Holiday,
    Registration,
    PaymentDue,
    Meeting,
    Other,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DeadlineInfo {
    pub deadline: Deadline,
    pub course_name: Option<String>,
    pub assignment_title: Option<String>,
    pub examination_title: Option<String>,
    pub quiz_title: Option<String>,
    pub time_remaining: Option<chrono::Duration>,
    pub is_overdue: bool,
    pub is_upcoming: bool,
    pub extension: Option<DeadlineExtension>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AcademicCalendar {
    pub events: Vec<CalendarEvent>,
    pub deadlines: Vec<DeadlineInfo>,
    pub date_range: TimeRange,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CalendarEvent {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub event_type: CalendarEventType,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub is_all_day: bool,
    pub course_id: Option<EntityId>,
    pub course_name: Option<String>,
    pub location: Option<String>,
    pub color: Option<String>,
}