//! Worker Service

use crate::common::{
    Worker, WorkerDashboard, WorkerTask, WorkerScheduleItem, WorkerProfile,
    WorkerFilters, WorkerListParams, PaginatedResult, Pagination, EntityId,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};

/// Worker Service
#[async_trait]
pub trait WorkerService: Send + Sync {
    async fn get_dashboard(&self, worker_id: EntityId) -> DomainResult<WorkerDashboard>;
    async fn get_profile(&self, worker_id: EntityId) -> DomainResult<WorkerProfile>;
    async fn update_profile(&self, worker_id: EntityId, cmd: UpdateWorkerProfileCommand) -> DomainResult<WorkerProfile>;
    async fn list_tasks(&self, worker_id: EntityId, params: WorkerListParams) -> DomainResult<PaginatedResult<WorkerTask>>;
    async fn update_task(&self, worker_id: EntityId, task_id: EntityId, cmd: UpdateWorkerTaskCommand) -> DomainResult<WorkerTask>;
    async fn list_schedule(&self, worker_id: EntityId, params: WorkerScheduleParams) -> DomainResult<PaginatedResult<WorkerScheduleItem>>;
    async fn list_notifications(&self, worker_id: EntityId, params: WorkerListParams) -> DomainResult<PaginatedResult<serde_json::Value>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateWorkerProfileCommand {
    pub phone: Option<String>,
    pub address: Option<String>,
    pub emergency_contact: Option<String>,
    pub emergency_phone: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateWorkerTaskCommand {
    pub status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WorkerScheduleParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}