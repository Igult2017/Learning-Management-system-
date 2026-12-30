//! Worker Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::common::{Pagination as CommonPagination, PaginatedResult};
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

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerStats {
    pub total_tasks: u32,
    pub completed_tasks: u32,
    pub pending_tasks: u32,
    pub upcoming_shifts: u32,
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

    // Stub implementation - would query actual worker data
    let dashboard = WorkerDashboard {
        worker_id: auth_user.id.to_string(),
        worker_name: format!("{} {}", auth_user.first_name, auth_user.last_name),
        department: Some("Facilities".to_string()),
        role_title: Some("Maintenance Worker".to_string()),
        assigned_tasks: vec![],
        upcoming_schedule: vec![],
        stats: WorkerStats {
            total_tasks: 0,
            completed_tasks: 0,
            pending_tasks: 0,
            upcoming_shifts: 0,
        },
    };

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

    // Stub implementation
    let profile = WorkerProfile {
        id: auth_user.id.to_string(),
        user_id: auth_user.id.to_string(),
        employee_number: "WRK001".to_string(),
        email: auth_user.email.clone(),
        first_name: auth_user.first_name.clone(),
        last_name: auth_user.last_name.clone(),
        phone: None,
        status: "Active".to_string(),
        department_id: Some("dept-1".to_string()),
        department_name: Some("Facilities".to_string()),
        role_title: Some("Maintenance Worker".to_string()),
        hire_date: "2024-01-15".to_string(),
        address: None,
        emergency_contact: None,
        emergency_phone: None,
    };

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

    // Stub implementation - would update actual profile
    let profile = WorkerProfile {
        id: auth_user.id.to_string(),
        user_id: auth_user.id.to_string(),
        employee_number: "WRK001".to_string(),
        email: auth_user.email.clone(),
        first_name: auth_user.first_name.clone(),
        last_name: auth_user.last_name.clone(),
        phone: cmd.phone,
        status: "Active".to_string(),
        department_id: Some("dept-1".to_string()),
        department_name: Some("Facilities".to_string()),
        role_title: Some("Maintenance Worker".to_string()),
        hire_date: "2024-01-15".to_string(),
        address: cmd.address,
        emergency_contact: cmd.emergency_contact,
        emergency_phone: cmd.emergency_phone,
    };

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

    // Stub implementation
    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        pagination,
    ))))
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

    // Stub implementation
    let task = WorkerTask {
        id: task_id.to_string(),
        title: "Sample Task".to_string(),
        description: Some("Task description".to_string()),
        status: cmd.status.unwrap_or("pending".to_string()),
        priority: "medium".to_string(),
        assigned_at: chrono::Utc::now().to_rfc3339(),
        due_date: None,
        completed_at: None,
        related_entity_type: None,
        related_entity_id: None,
    };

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

    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        pagination,
    ))))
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

    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        pagination,
    ))))
}

#[derive(Debug, Deserialize, Default)]
pub struct WorkerScheduleParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}