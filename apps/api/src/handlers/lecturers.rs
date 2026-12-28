//! Lecturer Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::lecturer::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List lecturers
pub async fn list_lecturers(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<LecturerListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Lecturer>>>> {
    if !state.has_permission(&[auth_user.role], Permission::LecturerList) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lecturers = state.lecturer_service.list_lecturers(params).await?;
    Ok(Json(ApiResponse::success(lecturers)))
}

/// Create lecturer
pub async fn create_lecturer(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateLecturerCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Lecturer>>)> {
    if !state.has_permission(&[auth_user.role], Permission::LecturerCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lecturer = state.lecturer_service.create_lecturer(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(lecturer))))
}

/// Get lecturer by ID
pub async fn get_lecturer(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Lecturer>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::LecturerRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lecturer = state
        .lecturer_service
        .get_lecturer(id.into())
        .await?
        .ok_or(ApiError::NotFound("Lecturer not found".into()))?;
    Ok(Json(ApiResponse::success(lecturer)))
}

/// Update lecturer
pub async fn update_lecturer(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateLecturerCommand>,
) -> ApiResult<Json<ApiResponse<Lecturer>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::LecturerUpdate)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lecturer = state
        .lecturer_service
        .update_lecturer(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(lecturer)))
}

/// Delete lecturer
pub async fn delete_lecturer(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::LecturerDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.lecturer_service.delete_lecturer(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get lecturer assignments
pub async fn get_assignments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<LecturerCourseAssignment>>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::LecturerRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    // This would use the course service or assignment service
    // For now return empty
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        params.pagination,
    ))))
}
