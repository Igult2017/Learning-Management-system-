//! Faculty Services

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

/// Faculty Service
#[async_trait]
pub trait FacultyService: Send + Sync {
    async fn create_faculty(&self, cmd: CreateFacultyCommand) -> DomainResult<Faculty>;
    async fn get_faculty(&self, id: EntityId) -> DomainResult<Faculty>;
    async fn get_faculty_with_departments(&self, id: EntityId) -> DomainResult<FacultyWithDepartments>;
    async fn update_faculty(&self, id: EntityId, cmd: UpdateFacultyCommand) -> DomainResult<Faculty>;
    async fn delete_faculty(&self, id: EntityId) -> DomainResult<()>;
    async fn list_faculties(&self, params: FacultyListParams) -> DomainResult<PaginatedResult<Faculty>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateFacultyCommand {
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub dean_id: Option<EntityId>,
    pub established_date: chrono::NaiveDate,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateFacultyCommand {
    pub name: Option<String>,
    pub code: Option<String>,
    pub description: Option<String>,
    pub dean_id: Option<EntityId>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FacultyListParams {
    pub pagination: Pagination,
    pub filters: FacultyFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FacultyFilters {
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FacultyWithDepartments {
    pub faculty: Faculty,
    pub departments: Vec<Department>,
}