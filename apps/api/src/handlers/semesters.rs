//! Semester Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::semester::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List semesters
pub async fn list_semesters(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<Vec<Semester>>>> {
    if !state.has_permission(&[auth_user.role], Permission::SemesterRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let semesters = state.semester_service.list_semesters().await?;
    Ok(Json(ApiResponse::success(semesters)))
}

/// Create semester
pub async fn create_semester(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateSemesterCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Semester>>)> {
    if !state.has_permission(&[auth_user.role], Permission::SemesterCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let semester = state.semester_service.create_semester(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(semester))))
}

/// Get current semester for academic year
pub async fn get_current(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(academic_year_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Semester>>> {
    let semester = state
        .semester_service
        .get_current(academic_year_id.into())
        .await?
        .ok_or(ApiError::NotFound("No current semester".into()))?;
    Ok(Json(ApiResponse::success(semester)))
}

/// Get semester
pub async fn get_semester(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Semester>>> {
    let semester = state
        .semester_service
        .get_semester(id.into())
        .await?
        .ok_or(ApiError::NotFound("Semester not found".into()))?;
    Ok(Json(ApiResponse::success(semester)))
}

/// Update semester
pub async fn update_semester(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateSemesterCommand>,
) -> ApiResult<Json<ApiResponse<Semester>>> {
    if !state.has_permission(&[auth_user.role], Permission::SemesterUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let semester = state
        .semester_service
        .update_semester(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(semester)))
}

/// Delete semester
pub async fn delete_semester(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::SemesterDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.semester_service.delete_semester(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}
