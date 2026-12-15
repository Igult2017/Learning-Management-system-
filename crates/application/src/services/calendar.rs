//! Calendar Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};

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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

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