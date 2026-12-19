//! Program Services

use crate::common::{
    DegreeType, EntityId, PaginatedResult, Pagination, Program, ProgramFilters, ProgramListParams,
    ProgramWithDetails, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Program Service
#[async_trait]
pub trait ProgramService: Send + Sync {
    async fn create_program(&self, cmd: CreateProgramCommand) -> DomainResult<Program>;
    async fn get_program(&self, id: EntityId) -> DomainResult<Program>;
    async fn get_program_with_details(&self, id: EntityId) -> DomainResult<ProgramWithDetails>;
    async fn update_program(
        &self,
        id: EntityId,
        cmd: UpdateProgramCommand,
    ) -> DomainResult<Program>;
    async fn delete_program(&self, id: EntityId) -> DomainResult<()>;
    async fn list_programs(
        &self,
        params: ProgramListParams,
    ) -> DomainResult<PaginatedResult<Program>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Program>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateProgramCommand {
    pub department_id: EntityId,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub degree_type: DegreeType,
    pub duration_years: u8,
    pub total_credits: u16,
    pub admission_requirements: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateProgramCommand {
    pub name: Option<String>,
    pub code: Option<String>,
    pub description: Option<String>,
    pub degree_type: Option<DegreeType>,
    pub duration_years: Option<u8>,
    pub total_credits: Option<u16>,
    pub admission_requirements: Option<String>,
    pub is_active: Option<bool>,
}
