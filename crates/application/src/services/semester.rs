//! Semester Services

use crate::common::{EntityId, PaginatedResult, Pagination, Semester, SemesterType, Sort};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use domain::errors::{DomainError, DomainResult};

/// Semester Service
#[async_trait]
pub trait SemesterService: Send + Sync {
    async fn create_semester(&self, cmd: CreateSemesterCommand) -> DomainResult<Semester>;
    async fn get_semester(&self, id: EntityId) -> DomainResult<Semester>;
    async fn get_current(&self, academic_year_id: EntityId) -> DomainResult<Option<Semester>>;
    async fn update_semester(
        &self,
        id: EntityId,
        cmd: UpdateSemesterCommand,
    ) -> DomainResult<Semester>;
    async fn delete_semester(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_year(&self, academic_year_id: EntityId) -> DomainResult<Vec<Semester>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateSemesterCommand {
    pub academic_year_id: EntityId,
    pub semester_type: SemesterType,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub registration_start: NaiveDate,
    pub registration_end: NaiveDate,
    pub exam_start: NaiveDate,
    pub exam_end: NaiveDate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateSemesterCommand {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub registration_start: Option<NaiveDate>,
    pub registration_end: Option<NaiveDate>,
    pub exam_start: Option<NaiveDate>,
    pub exam_end: Option<NaiveDate>,
    pub is_active: Option<bool>,
}
