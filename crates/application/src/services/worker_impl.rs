//! Worker Service Implementation

use crate::common::{
    Worker, WorkerDashboard, WorkerTask, WorkerScheduleItem, WorkerProfile,
    WorkerFilters, WorkerListParams, PaginatedResult, Pagination, EntityId,
    WorkerStats,
};
use crate::services::worker::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use infrastructure::repositories::WorkerRepository;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Worker Service Implementation
pub struct WorkerServiceImpl {
    pool: PgPool,
    worker_repo: Arc<dyn WorkerRepository>,
}

impl WorkerServiceImpl {
    pub fn new(pool: PgPool, worker_repo: Arc<dyn WorkerRepository>) -> Self {
        Self { pool, worker_repo }
    }
}

#[async_trait]
impl WorkerService for WorkerServiceImpl {
    async fn get_dashboard(&self, worker_id: EntityId) -> DomainResult<WorkerDashboard> {
        let worker = self.worker_repo
            .get_by_id(worker_id)
            .await?
            .ok_or(DomainError::NotFound("Worker not found".into()))?;

        let tasks = self.worker_repo.get_worker_tasks(worker_id, None).await?;
        let schedule = self.worker_repo.get_worker_schedule(worker_id, None, None).await?;

        let pending_tasks = tasks.iter().filter(|t| t.status == "pending").count() as u32;
        let completed_tasks = tasks.iter().filter(|t| t.status == "completed").count() as u32;
        let upcoming_shifts = schedule.iter().filter(|s| {
            DateTime::parse_from_rfc3339(&s.start_time).map(|dt| dt > Utc::now()).unwrap_or(false)
        }).count() as u32;

        Ok(WorkerDashboard {
            worker_id: worker.id.to_string(),
            worker_name: format!("{} {}", worker.first_name, worker.last_name),
            department: worker.department_id.map(|id| id.to_string()),
            role_title: worker.role_title,
            assigned_tasks: tasks.into_iter().take(5).collect(),
            upcoming_schedule: schedule.into_iter().take(5).collect(),
            stats: WorkerStats {
                total_tasks: tasks.len() as u32,
                completed_tasks,
                pending_tasks,
                upcoming_shifts,
            },
        })
    }

    async fn get_profile(&self, worker_id: EntityId) -> DomainResult<WorkerProfile> {
        let worker = self.worker_repo
            .get_by_id(worker_id)
            .await?
            .ok_or(DomainError::NotFound("Worker not found".into()))?;

        Ok(WorkerProfile {
            id: worker.id.to_string(),
            user_id: worker.user_id.to_string(),
            employee_number: worker.employee_number,
            email: worker.email,
            first_name: worker.first_name,
            last_name: worker.last_name,
            phone: worker.phone,
            status: worker.status,
            department_id: worker.department_id.map(|id| id.to_string()),
            department_name: None, // Would join with department table
            role_title: worker.role_title,
            hire_date: worker.hire_date,
            address: worker.address,
            emergency_contact: worker.emergency_contact,
            emergency_phone: worker.emergency_phone,
        })
    }

    async fn update_profile(
        &self,
        worker_id: EntityId,
        cmd: UpdateWorkerProfileCommand,
    ) -> DomainResult<WorkerProfile> {
        let mut worker = self.worker_repo
            .get_by_id(worker_id)
            .await?
            .ok_or(DomainError::NotFound("Worker not found".into()))?;

        if let Some(phone) = cmd.phone {
            worker.phone = Some(phone);
        }
        if let Some(address) = cmd.address {
            worker.address = Some(address);
        }
        if let Some(emergency_contact) = cmd.emergency_contact {
            worker.emergency_contact = Some(emergency_contact);
        }
        if let Some(emergency_phone) = cmd.emergency_phone {
            worker.emergency_phone = Some(emergency_phone);
        }

        worker.updated_at = Utc::now();
        worker.version += 1;

        let updated = self.worker_repo.update(&worker).await?;

        Ok(WorkerProfile {
            id: updated.id.to_string(),
            user_id: updated.user_id.to_string(),
            employee_number: updated.employee_number,
            email: updated.email,
            first_name: updated.first_name,
            last_name: updated.last_name,
            phone: updated.phone,
            status: updated.status,
            department_id: updated.department_id.map(|id| id.to_string()),
            department_name: None,
            role_title: updated.role_title,
            hire_date: updated.hire_date,
            address: updated.address,
            emergency_contact: updated.emergency_contact,
            emergency_phone: updated.emergency_phone,
        })
    }

    async fn list_tasks(
        &self,
        worker_id: EntityId,
        params: WorkerListParams,
    ) -> DomainResult<PaginatedResult<WorkerTask>> {
        let pagination = Pagination {
            page: params.page.unwrap_or(1),
            per_page: params.per_page.unwrap_or(20),
        };

        let tasks = self.worker_repo.get_worker_tasks(worker_id, params.status).await?;
        
        let start = ((pagination.page - 1) * pagination.per_page) as usize;
        let end = (start + pagination.per_page as usize).min(tasks.len());
        let paginated = tasks[start..end].to_vec();

        Ok(PaginatedResult::new(paginated, tasks.len() as u64, pagination))
    }

    async fn update_task(
        &self,
        worker_id: EntityId,
        task_id: EntityId,
        cmd: UpdateWorkerTaskCommand,
    ) -> DomainResult<WorkerTask> {
        // First verify the task belongs to this worker
        let tasks = self.worker_repo.get_worker_tasks(worker_id, None).await?;
        let task = tasks.into_iter()
            .find(|t| t.id == task_id)
            .ok_or(DomainError::NotFound("Task not found".into()))?;

        let mut updated = task;
        if let Some(status) = cmd.status {
            updated.status = status;
            if updated.status == "completed" {
                updated.completed_at = Some(Utc::now().to_rfc3339());
            }
        }

        self.worker_repo.update_task(&updated).await
    }

    async fn list_schedule(
        &self,
        worker_id: EntityId,
        params: WorkerScheduleParams,
    ) -> DomainResult<PaginatedResult<WorkerScheduleItem>> {
        let pagination = Pagination {
            page: params.page.unwrap_or(1),
            per_page: params.per_page.unwrap_or(20),
        };

        let schedule = self.worker_repo.get_worker_schedule(
            worker_id,
            params.start_date,
            params.end_date,
        ).await?;

        let start = ((pagination.page - 1) * pagination.per_page) as usize;
        let end = (start + pagination.per_page as usize).min(schedule.len());
        let paginated = schedule[start..end].to_vec();

        Ok(PaginatedResult::new(paginated, schedule.len() as u64, pagination))
    }

    async fn list_notifications(
        &self,
        worker_id: EntityId,
        params: WorkerListParams,
    ) -> DomainResult<PaginatedResult<serde_json::Value>> {
        let pagination = Pagination {
            page: params.page.unwrap_or(1),
            per_page: params.per_page.unwrap_or(20),
        };

        // TODO: Query from notification table
        Ok(PaginatedResult::new(vec![], 0, pagination))
    }
}