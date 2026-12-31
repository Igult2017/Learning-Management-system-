//! Worker Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::common::{Pagination as CommonPagination, PaginatedResult};
use application::services::worker::{WorkerService, WorkerDashboard as ServiceWorkerDashboard, WorkerProfile as ServiceWorkerProfile, WorkerTask as ServiceWorkerTask, WorkerScheduleItem as ServiceWorkerScheduleItem, WorkerStats as ServiceWorkerStats, WorkerProfileUpdate as ServiceWorkerProfileUpdate, WorkerTaskUpdate as ServiceWorkerTaskUpdate, WorkerListParams as ServiceWorkerListParams, WorkerScheduleParams as ServiceWorkerScheduleParams};
use axum::{extract::State, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::common::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerDashboard {
    pub worker_id: String,
    pub worker_name: String,
    pub department: Option<String>,
    pub role_title: Option<String>,
    pub assigned_tasks: Vec<WorkerTask>,
    pub upcoming_schedule: Vec<WorkerScheduleItem>,
    pub stats: WorkerStats,
}

impl From<ServiceWorkerDashboard> for WorkerDashboard {
    fn from(d: ServiceWorkerDashboard) -> Self {
        Self {
            worker_id: d.worker_id,
            worker_name: d.worker_name,
            department: d.department,
            role_title: d.role_title,
            assigned_tasks: d.assigned_tasks.into_iter().map(Into::into).collect(),
            upcoming_schedule: d.upcoming_schedule.into_iter().map(Into::into).collect(),
            stats: d.stats.into(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerTask {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub assigned_at: String,
    pub due_date: Option<String>,
    pub completed_at: Option<String>,
    pub related_entity_type: Option<String>,
    pub related_entity_id: Option<String>,
}

impl From<ServiceWorkerTask> for WorkerTask {
    fn from(t: ServiceWorkerTask) -> Self {
        Self {
            id: t.id.to_string(),
            title: t.title,
            description: t.description,
            status: t.status,
            priority: t.priority,
            assigned_at: t.assigned_at,
            due_date: t.due_date,
            completed_at: t.completed_at,
            related_entity_type: t.related_entity_type,
            related_entity_id: t.related_entity_id.map(|id| id.to_string()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerScheduleItem {
    pub id: String,
    pub title: String,
    pub r#type: String,
    pub start_time: String,
    pub end_time: String,
    pub location: Option<String>,
    pub description: Option<String>,
}

impl From<ServiceWorkerScheduleItem> for WorkerScheduleItem {
    fn from(s: ServiceWorkerScheduleItem) -> Self {
        Self {
            id: s.id.to_string(),
            title: s.title,
            r#type: s.item_type,
            start_time: s.start_time,
            end_time: s.end_time,
            location: s.location,
            description: s.description,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerStats {
    pub total_tasks: u32,
    pub completed_tasks: u32,
    pub pending_tasks: u32,
    pub upcoming_shifts: u32,
}

impl From<ServiceWorkerStats> for WorkerStats {
    fn from(s: ServiceWorkerStats) -> Self {
        Self {
            total_tasks: s.total_tasks,
            completed_tasks: s.completed_tasks,
            pending_tasks: s.pending_tasks,
            upcoming_shifts: s.upcoming_shifts,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerProfile {
    pub id: String,
    pub user_id: String,
    pub employee_number: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub status: String,
    pub department_id: Option<String>,
    pub department_name: Option<String>,
    pub role_title: Option<String>,
    pub hire_date: String,
    pub address: Option<String>,
    pub emergency_contact: Option<String>,
    pub emergency_phone: Option<String>,
}

impl From<ServiceWorkerProfile> for WorkerProfile {
    fn from(p: ServiceWorkerProfile) -> Self {
        Self {
            id: p.id,
            user_id: p.user_id,
            employee_number: p.employee_number,
            email: p.email,
            first_name: p.first_name,
            last_name: p.last_name,
            phone: p.phone,
            status: p.status,
            department_id: p.department_id,
            department_name: p.department_name,
            role_title: p.role_title,
            hire_date: p.hire_date,
            address: p.address,
            emergency_contact: p.emergency_contact,
            emergency_phone: p.emergency_phone,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct WorkerProfileUpdate {
    pub phone: Option<String>,
    pub address: Option<String>,
    pub emergency_contact: Option<String>,
    pub emergency_phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WorkerTaskUpdate {
    pub status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WorkerListParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub status: Option<String>,
}

impl Default for WorkerListParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(20),
            status: None,
        }
    }
}

/// Get worker dashboard
pub async fn get_dashboard(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<WorkerDashboard>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerDashboardView) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let dashboard = state.worker_service
        .get_dashboard(auth_user.id)
        .await?
        .into();

    Ok(Json(ApiResponse::success(dashboard)))
}

/// Get worker profile
pub async fn get_profile(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<WorkerProfile>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let profile = state.worker_service
        .get_profile(auth_user.id)
        .await?
        .into();

    Ok(Json(ApiResponse::success(profile)))
}

/// Update worker profile
pub async fn update_profile(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<WorkerProfileUpdate>,
) -> ApiResult<Json<ApiResponse<WorkerProfile>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let service_cmd = application::services::worker::UpdateWorkerProfileCommand {
        phone: cmd.phone,
        address: cmd.address,
        emergency_contact: cmd.emergency_contact,
        emergency_phone: cmd.emergency_phone,
    };

    let profile = state.worker_service
        .update_profile(auth_user.id, service_cmd)
        .await?
        .into();

    Ok(Json(ApiResponse::success(profile)))
}

/// List worker tasks
pub async fn list_tasks(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<WorkerListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<WorkerTask>>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerTaskView) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    let service_params = application::services::worker::WorkerListParams {
        page: Some(pagination.page),
        per_page: Some(pagination.per_page),
        status: params.status,
    };

    let result = state.worker_service
        .list_tasks(auth_user.id, service_params)
        .await?;

    let mapped = PaginatedResult {
        data: result.data.into_iter().map(Into::into).collect(),
        total: result.total,
        pagination: result.pagination,
    };

    Ok(Json(ApiResponse::success(mapped)))
}

/// Update worker task
pub async fn update_task(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(task_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<WorkerTaskUpdate>,
) -> ApiResult<Json<ApiResponse<WorkerTask>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerTaskView) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let service_cmd = application::services::worker::UpdateWorkerTaskCommand {
        status: cmd.status,
        notes: cmd.notes,
    };

    let task = state.worker_service
        .update_task(auth_user.id, task_id.into(), service_cmd)
        .await?
        .into();

    Ok(Json(ApiResponse::success(task)))
}

/// List worker schedule
pub async fn list_schedule(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<WorkerScheduleParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<WorkerScheduleItem>>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerScheduleView) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    let service_params = application::services::worker::WorkerScheduleParams {
        page: Some(pagination.page),
        per_page: Some(pagination.per_page),
        start_date: params.start_date,
        end_date: params.end_date,
    };

    let result = state.worker_service
        .list_schedule(auth_user.id, service_params)
        .await?;

    let mapped = PaginatedResult {
        data: result.data.into_iter().map(Into::into).collect(),
        total: result.total,
        pagination: result.pagination,
    };

    Ok(Json(ApiResponse::success(mapped)))
}

/// List worker notifications
pub async fn list_notifications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<WorkerListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<serde_json::Value>>>> {
    if !state.has_permission(&[auth_user.role], Permission::WorkerRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    let service_params = application::services::worker::WorkerListParams {
        page: Some(pagination.page),
        per_page: Some(pagination.per_page),
        status: params.status,
    };

    let result = state.worker_service
        .list_notifications(auth_user.id, service_params)
        .await?;

    let mapped = PaginatedResult {
        data: result.data,
        total: result.total,
        pagination: result.pagination,
    };

    Ok(Json(ApiResponse::success(mapped)))
}

#[derive(Debug, Deserialize, Default)]
pub struct WorkerScheduleParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}