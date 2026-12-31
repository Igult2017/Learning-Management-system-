//! Worker Repository Implementation

use application::common::{
    Worker, WorkerDashboard, WorkerTask, WorkerScheduleItem, WorkerProfile,
    WorkerFilters, WorkerListParams, EntityId, PaginatedResult, Pagination,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Worker Repository Trait
#[async_trait]
pub trait WorkerRepository: Send + Sync {
    async fn create(&self, worker: &Worker) -> DomainResult<Worker>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Worker>>;
    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Worker>>;
    async fn get_by_employee_number(&self, emp_number: &str) -> DomainResult<Option<Worker>>;
    async fn update(&self, worker: &Worker) -> DomainResult<Worker>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: WorkerListParams) -> DomainResult<PaginatedResult<Worker>>;
    async fn get_worker_tasks(&self, worker_id: EntityId, status: Option<String>) -> DomainResult<Vec<WorkerTask>>;
    async fn get_worker_schedule(&self, worker_id: EntityId, start_date: Option<String>, end_date: Option<String>) -> DomainResult<Vec<WorkerScheduleItem>>;
    async fn create_task(&self, task: &WorkerTask) -> DomainResult<WorkerTask>;
    async fn update_task(&self, task: &WorkerTask) -> DomainResult<WorkerTask>;
    async fn create_schedule_item(&self, item: &WorkerScheduleItem) -> DomainResult<WorkerScheduleItem>;
}

/// Worker Repository Implementation
pub struct WorkerRepositoryImpl {
    pool: PgPool,
}

impl WorkerRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_worker(&self, row: sqlx::postgres::PgRow) -> Worker {
        Worker {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            user_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("user_id").into_bytes())),
            employee_number: row.get("employee_number"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
            email: row.get("email"),
            phone: row.get("phone"),
            status: row.get("status"),
            department_id: row.get::<Option<Uuid>, _>("department_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            role_title: row.get("role_title"),
            hire_date: row.get("hire_date"),
            address: row.get("address"),
            emergency_contact: row.get("emergency_contact"),
            emergency_phone: row.get("emergency_phone"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }

    fn map_task(&self, row: sqlx::postgres::PgRow) -> application::common::WorkerTask {
        application::common::WorkerTask {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            worker_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("worker_id").into_bytes())),
            title: row.get("title"),
            description: row.get("description"),
            status: row.get("status"),
            priority: row.get("priority"),
            assigned_at: row.get("assigned_at"),
            due_date: row.get("due_date"),
            completed_at: row.get("completed_at"),
            related_entity_type: row.get("related_entity_type"),
            related_entity_id: row.get::<Option<Uuid>, _>("related_entity_id").map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        }
    }

    fn map_schedule_item(&self, row: sqlx::postgres::PgRow) -> application::common::WorkerScheduleItem {
        application::common::WorkerScheduleItem {
            id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            worker_id: EntityId::from(Ulid::from_bytes(row.get::<Uuid, _>("worker_id").into_bytes())),
            title: row.get("title"),
            item_type: row.get("item_type"),
            start_time: row.get("start_time"),
            end_time: row.get("end_time"),
            location: row.get("location"),
            description: row.get("description"),
        }
    }
}

#[async_trait]
impl application::repositories::WorkerRepository for WorkerRepositoryImpl {
    async fn create(&self, worker: &Worker) -> DomainResult<Worker> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO workers (id, user_id, employee_number, first_name, last_name, email, phone, status, department_id, role_title, hire_date, address, emergency_contact, emergency_phone, created_at, updated_at, version)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $16)
            "#,
            id,
            Uuid::from_bytes(worker.user_id.into_bytes()),
            worker.employee_number,
            worker.first_name,
            worker.last_name,
            worker.email,
            worker.phone,
            worker.status,
            worker.department_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            worker.role_title,
            worker.hire_date,
            worker.address,
            worker.emergency_contact,
            worker.emergency_phone,
            chrono::Utc::now()
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(Worker {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..worker.clone()
        })
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Worker>> {
        let row = sqlx::query!(
            "SELECT * FROM workers WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_worker(r)))
    }

    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Worker>> {
        let row = sqlx::query!(
            "SELECT * FROM workers WHERE user_id = $1",
            Uuid::from_bytes(user_id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_worker(r)))
    }

    async fn get_by_employee_number(&self, emp_number: &str) -> DomainResult<Option<Worker>> {
        let row = sqlx::query!(
            "SELECT * FROM workers WHERE employee_number = $1",
            emp_number
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| self.map_worker(r)))
    }

    async fn update(&self, worker: &Worker) -> DomainResult<Worker> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE workers SET first_name = $1, last_name = $2, email = $2, phone = $3, status = $4, department_id = $5, role_title = $6, address = $6, emergency_contact = $7, emergency_phone = $8, updated_at = $9, version = version + 1 WHERE id = $10",
            worker.first_name,
            worker.last_name,
            worker.email,
            worker.phone,
            worker.status,
            worker.department_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            worker.role_title,
            worker.address,
            worker.emergency_contact,
            worker.emergency_phone,
            chrono::Utc::now(),
            Uuid::from_bytes(worker.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_by_id(worker.id).await?.ok_or(DomainError::NotFound("Worker not found".into()))
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM workers WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list(&self, params: application::common::WorkerListParams) -> DomainResult<application::common::PaginatedResult<application::common::Worker>> {
        let pagination = application::common::Pagination {
            page: params.page.unwrap_or(1),
            per_page: params.per_page.unwrap_or(20),
        };

        let rows = sqlx::query!(
            "SELECT * FROM workers ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM workers")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;

        let mapped: Vec<application::common::Worker> = rows.into_iter().map(|r| self.map_worker(r)).collect();

        Ok(application::common::PaginatedResult::new(mapped, total, pagination))
    }

    async fn get_worker_tasks(&self, worker_id: EntityId, status: Option<String>) -> DomainResult<Vec<application::common::WorkerTask>> {
        let rows = if let Some(s) = status {
            sqlx::query!(
                "SELECT * FROM worker_tasks WHERE worker_id = $1 AND status = $2 ORDER BY assigned_at DESC",
                Uuid::from_bytes(worker_id.into_bytes()),
                s
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        } else {
            sqlx::query!(
                "SELECT * FROM worker_tasks WHERE worker_id = $1 ORDER BY assigned_at DESC",
                Uuid::from_bytes(worker_id.into_bytes())
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        };

        Ok(rows.into_iter().map(|r| self.map_task(r)).collect())
    }

    async fn get_worker_schedule(&self, worker_id: EntityId, start_date: Option<String>, end_date: Option<String>) -> DomainResult<Vec<application::common::WorkerScheduleItem>> {
        let rows = if let (Some(start), Some(end)) = (start_date, end_date) {
            sqlx::query!(
                "SELECT * FROM worker_schedule WHERE worker_id = $1 AND start_time >= $2 AND end_time <= $3 ORDER BY start_time ASC",
                Uuid::from_bytes(worker_id.into_bytes()),
                start,
                end
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        } else {
            sqlx::query!(
                "SELECT * FROM worker_schedule WHERE worker_id = $1 ORDER BY start_time ASC",
                Uuid::from_bytes(worker_id.into_bytes())
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
        };

        Ok(rows.into_iter().map(|r| self.map_schedule_item(r)).collect())
    }

    async fn create_task(&self, task: &application::common::WorkerTask) -> DomainResult<application::common::WorkerTask> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO worker_tasks (id, worker_id, title, description, status, priority, assigned_at, due_date, completed_at, related_entity_type, related_entity_id, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            "#,
            id,
            Uuid::from_bytes(task.worker_id.into_bytes()),
            task.title,
            task.description,
            task.status,
            task.priority,
            task.assigned_at,
            task.due_date,
            task.completed_at,
            task.related_entity_type,
            task.related_entity_id.map(|id| Uuid::from_bytes(id.into_bytes())),
            chrono::Utc::now(),
            chrono::Utc::now()
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(application::common::WorkerTask {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..task.clone()
        })
    }

    async fn update_task(&self, task: &application::common::WorkerTask) -> DomainResult<application::common::WorkerTask> {
        let now = chrono::Utc::now();

        sqlx::query!(
            "UPDATE worker_tasks SET title = $1, description = $2, status = $3, priority = $4, due_date = $5, completed_at = $6, updated_at = $7 WHERE id = $8",
            task.title,
            task.description,
            task.status,
            task.priority,
            task.due_date,
            task.completed_at,
            chrono::Utc::now(),
            Uuid::from_bytes(task.id.into_bytes())
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_task_by_id(task.id).await
    }

    async fn create_schedule_item(&self, item: &application::common::WorkerScheduleItem) -> DomainResult<application::common::WorkerScheduleItem> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        sqlx::query!(
            r#"
            INSERT INTO worker_schedule (id, worker_id, title, item_type, start_time, end_time, location, description, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            id,
            Uuid::from_bytes(item.worker_id.into_bytes()),
            item.title,
            item.item_type,
            item.start_time,
            item.end_time,
            item.location,
            item.description,
            chrono::Utc::now(),
            chrono::Utc::now()
        )
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(application::common::WorkerScheduleItem {
            id: EntityId::from(Ulid::from_bytes(id.into_bytes())),
            ..item.clone()
        })
    }
}

impl WorkerRepositoryImpl {
    async fn get_task_by_id(&self, id: application::common::EntityId) -> DomainResult<application::common::WorkerTask> {
        let row = sqlx::query!(
            "SELECT * FROM worker_tasks WHERE id = $1",
            Uuid::from_bytes(id.into_bytes())
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?
        .ok_or(DomainError::NotFound("Worker task not found".into()))?;

        Ok(self.map_task(row))
    }
}