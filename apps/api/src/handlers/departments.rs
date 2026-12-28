//! Department Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::department::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List departments
pub async fn list_departments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<DepartmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Department>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let departments = state.department_service.list_departments(params).await?;
    Ok(Json(ApiResponse::success(departments)))
}

/// Create department
pub async fn create_department(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateDepartmentCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Department>>)> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let department = state.department_service.create_department(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(department))))
}

/// Get department
pub async fn get_department(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Department>>> {
    let department = state
        .department_service
        .get_department(id.into())
        .await?
        .ok_or(ApiError::NotFound("Department not found".into()))?;
    Ok(Json(ApiResponse::success(department)))
}

/// Update department
pub async fn update_department(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateDepartmentCommand>,
) -> ApiResult<Json<ApiResponse<Department>>> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let department = state
        .department_service
        .update_department(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(department)))
}

/// Delete department
pub async fn delete_department(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .department_service
        .delete_department(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get department head
pub async fn get_head(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<DepartmentWithHead>>> {
    let department = state
        .department_service
        .get_department_with_head(id.into())
        .await?
        .ok_or(ApiError::NotFound("Department not found".into()))?;
    Ok(Json(ApiResponse::success(department)))
}

/// Get department programs
pub async fn get_programs(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Program>>>> {
    let programs = state.department_service.get_programs(id.into()).await?;
    Ok(Json(ApiResponse::success(programs)))
}
