//! Module Services

use crate::common::{CourseModule, EntityId, PaginatedResult};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Module Service
#[async_trait]
pub trait ModuleService: Send + Sync {
    async fn create_module(&self, cmd: CreateModuleCommand) -> DomainResult<CourseModule>;
    async fn get_module(&self, id: EntityId) -> DomainResult<CourseModule>;
    async fn update_module(
        &self,
        id: EntityId,
        cmd: UpdateModuleCommand,
    ) -> DomainResult<CourseModule>;
    async fn delete_module(&self, id: EntityId) -> DomainResult<()>;
    async fn reorder_modules(
        &self,
        course_id: EntityId,
        module_ids: Vec<EntityId>,
    ) -> DomainResult<()>;
    async fn publish_module(&self, id: EntityId) -> DomainResult<CourseModule>;
    async fn get_course_modules(&self, course_id: EntityId) -> DomainResult<Vec<CourseModule>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateModuleCommand {
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub order: u16,
    pub release_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateModuleCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub order: Option<u16>,
    pub release_date: Option<DateTime<Utc>>,
    pub is_published: Option<bool>,
}
