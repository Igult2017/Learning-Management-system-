//! Department Services

use crate::common::{
    Department, DepartmentFilters, DepartmentListParams, DepartmentWithHead, EntityId,
    PaginatedResult, Pagination, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Department Service
#[async_trait]
pub trait DepartmentService: Send + Sync {
    async fn create_department(&self, cmd: CreateDepartmentCommand) -> DomainResult<Department>;
    async fn get_department(&self, id: EntityId) -> DomainResult<Department>;
    async fn get_department_with_head(&self, id: EntityId) -> DomainResult<DepartmentWithHead>;
    async fn update_department(
        &self,
        id: EntityId,
        cmd: UpdateDepartmentCommand,
    ) -> DomainResult<Department>;
    async fn delete_department(&self, id: EntityId) -> DomainResult<()>;
    async fn list_departments(
        &self,
        params: DepartmentListParams,
    ) -> DomainResult<PaginatedResult<Department>>;
    async fn get_by_faculty(&self, faculty_id: EntityId) -> DomainResult<Vec<Department>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateDepartmentCommand {
    pub faculty_id: EntityId,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub head_id: Option<EntityId>,
    pub established_date: chrono::NaiveDate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateDepartmentCommand {
    pub name: Option<String>,
    pub code: Option<String>,
    pub description: Option<String>,
    pub head_id: Option<EntityId>,
    pub is_active: Option<bool>,
}
