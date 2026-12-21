//! Lecturer Management Services

use crate::common::{
    AcademicTitle, DomainEmploymentStatus, EmployeeNumber, EntityId, Lecturer, LecturerFilters,
    LecturerListParams, OfficeHours, PaginatedResult, Pagination, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Lecturer Service
#[async_trait]
pub trait LecturerService: Send + Sync {
    async fn create_lecturer(&self, cmd: CreateLecturerCommand) -> DomainResult<Lecturer>;
    async fn get_lecturer(&self, id: EntityId) -> DomainResult<Lecturer>;
    async fn get_lecturer_by_user_id(&self, user_id: EntityId) -> DomainResult<Lecturer>;
    async fn get_lecturer_by_employee_number(
        &self,
        emp_number: &EmployeeNumber,
    ) -> DomainResult<Lecturer>;
    async fn update_lecturer(
        &self,
        id: EntityId,
        cmd: UpdateLecturerCommand,
    ) -> DomainResult<Lecturer>;
    async fn delete_lecturer(&self, id: EntityId) -> DomainResult<()>;
    async fn list_lecturers(
        &self,
        params: LecturerListParams,
    ) -> DomainResult<PaginatedResult<Lecturer>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Lecturer>>;
}

/// Lecturer Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateLecturerCommand {
    pub user_id: EntityId,
    pub employee_number: String,
    pub title: AcademicTitle,
    pub specialization: Vec<String>,
    pub qualification: String,
    pub department_id: EntityId,
    pub hire_date: chrono::NaiveDate,
    pub employment_status: DomainEmploymentStatus,
    pub office_location: Option<String>,
    pub office_hours: Option<OfficeHours>,
    pub max_course_load: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateLecturerCommand {
    pub title: Option<AcademicTitle>,
    pub specialization: Option<Vec<String>>,
    pub qualification: Option<String>,
    pub department_id: Option<EntityId>,
    pub employment_status: Option<DomainEmploymentStatus>,
    pub office_location: Option<String>,
    pub office_hours: Option<OfficeHours>,
    pub max_course_load: Option<u8>,
}
