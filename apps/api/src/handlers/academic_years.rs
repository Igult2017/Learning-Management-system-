//! Academic Year Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::academic_year::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;
use crate::common::*;

/// List academic years
pub async fn list_academic_years(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<Vec<AcademicYear>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AcademicYearRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let years = state.academic_year_service.list_academic_years().await?;
    Ok(Json(ApiResponse::success(years)))
}

/// Create academic year
pub async fn create_academic_year(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateAcademicYearCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<AcademicYear>>)> {
    if !state.has_permission(&[auth_user.role], Permission::AcademicYearCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let year = state
        .academic_year_service
        .create_academic_year(cmd)
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(year))))
}

/// Get current academic year
pub async fn get_current(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<AcademicYear>>> {
    let year = state
        .academic_year_service
        .get_current()
        .await?
        .ok_or(ApiError::NotFound("No current academic year".into()))?;
    Ok(Json(ApiResponse::success(year)))
}

/// Get academic year
pub async fn get_academic_year(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<AcademicYear>>> {
    let year = state
        .academic_year_service
        .get_academic_year(id.into())
        .await?
        .ok_or(ApiError::NotFound("Academic year not found".into()))?;
    Ok(Json(ApiResponse::success(year)))
}

/// Update academic year
pub async fn update_academic_year(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateAcademicYearCommand>,
) -> ApiResult<Json<ApiResponse<AcademicYear>>> {
    if !state.has_permission(&[auth_user.role], Permission::AcademicYearUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let year = state
        .academic_year_service
        .update_academic_year(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(year)))
}

/// Delete academic year
pub async fn delete_academic_year(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::AcademicYearDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .academic_year_service
        .delete_academic_year(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get semesters for academic year
pub async fn get_semesters(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Semester>>>> {
    let semesters = state.academic_year_service.get_semesters(id.into()).await?;
    Ok(Json(ApiResponse::success(semesters)))
}
