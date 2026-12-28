//! Faculty Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::faculty::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List faculties
pub async fn list_faculties(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<FacultyListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Faculty>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let faculties = state.faculty_service.list_faculties(params).await?;
    Ok(Json(ApiResponse::success(faculties)))
}

/// Create faculty
pub async fn create_faculty(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateFacultyCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Faculty>>)> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let faculty = state.faculty_service.create_faculty(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(faculty))))
}

/// Get faculty
pub async fn get_faculty(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Faculty>>> {
    let faculty = state
        .faculty_service
        .get_faculty(id.into())
        .await?
        .ok_or(ApiError::NotFound("Faculty not found".into()))?;
    Ok(Json(ApiResponse::success(faculty)))
}

/// Update faculty
pub async fn update_faculty(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateFacultyCommand>,
) -> ApiResult<Json<ApiResponse<Faculty>>> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let faculty = state.faculty_service.update_faculty(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(faculty)))
}

/// Delete faculty
pub async fn delete_faculty(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::DepartmentDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.faculty_service.delete_faculty(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get faculty with departments
pub async fn get_departments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<FacultyWithDepartments>>> {
    let faculty = state
        .faculty_service
        .get_faculty_with_departments(id.into())
        .await?
        .ok_or(ApiError::NotFound("Faculty not found".into()))?;
    Ok(Json(ApiResponse::success(faculty)))
}
