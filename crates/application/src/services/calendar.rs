//! Calendar Services

use crate::common::{
    AcademicCalendar, AcademicEvent, CalendarEventType, CalendarParams, CreateAcademicEventCommand,
    EntityId, UpdateAcademicEventCommand,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Calendar Service
#[async_trait]
pub trait CalendarService: Send + Sync {
    async fn get_student_calendar(
        &self,
        student_id: EntityId,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar>;
    async fn get_lecturer_calendar(
        &self,
        lecturer_id: EntityId,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar>;
    async fn get_course_calendar(
        &self,
        course_id: EntityId,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar>;
    async fn add_academic_event(
        &self,
        cmd: CreateAcademicEventCommand,
    ) -> DomainResult<AcademicEvent>;
    async fn update_academic_event(
        &self,
        id: EntityId,
        cmd: UpdateAcademicEventCommand,
    ) -> DomainResult<AcademicEvent>;
    async fn delete_academic_event(&self, id: EntityId) -> DomainResult<()>;
}
