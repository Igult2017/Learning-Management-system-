//! Academic Year Services

use crate::common::{
    AcademicYear, AcademicYearStatus, EntityId, PaginatedResult, Pagination, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use domain::errors::{DomainError, DomainResult};

/// Academic Year Service
#[async_trait]
pub trait AcademicYearService: Send + Sync {
    async fn create_academic_year(
        &self,
        cmd: CreateAcademicYearCommand,
    ) -> DomainResult<AcademicYear>;
    async fn get_academic_year(&self, id: EntityId) -> DomainResult<AcademicYear>;
    async fn get_current(&self) -> DomainResult<Option<AcademicYear>>;
    async fn update_academic_year(
        &self,
        id: EntityId,
        cmd: UpdateAcademicYearCommand,
    ) -> DomainResult<AcademicYear>;
    async fn delete_academic_year(&self, id: EntityId) -> DomainResult<()>;
    async fn list_academic_years(&self) -> DomainResult<Vec<AcademicYear>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAcademicYearCommand {
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub status: AcademicYearStatus,
    pub registration_start: NaiveDate,
    pub registration_end: NaiveDate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAcademicYearCommand {
    pub name: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub status: Option<AcademicYearStatus>,
    pub registration_start: Option<NaiveDate>,
    pub registration_end: Option<NaiveDate>,
}
