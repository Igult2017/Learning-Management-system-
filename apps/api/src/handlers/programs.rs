//! Program Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::program::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List programs
pub async fn list_programs(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ProgramListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Program>>>> {
    if !state.has_permission(&[auth_user.role], Permission::ProgramRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let programs = state.program_service.list_programs(params).await?;
    Ok(Json(ApiResponse::success(programs)))
}

/// Create program
pub async fn create_program(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateProgramCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Program>>)> {
    if !state.has_permission(&[auth_user.role], Permission::ProgramCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let program = state.program_service.create_program(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(program))))
}

/// Get program
pub async fn get_program(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Program>>> {
    let program = state
        .program_service
        .get_program(id.into())
        .await?
        .ok_or(ApiError::NotFound("Program not found".into()))?;
    Ok(Json(ApiResponse::success(program)))
}

/// Update program
pub async fn update_program(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateProgramCommand>,
) -> ApiResult<Json<ApiResponse<Program>>> {
    if !state.has_permission(&[auth_user.role], Permission::ProgramUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let program = state.program_service.update_program(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(program)))
}

/// Delete program
pub async fn delete_program(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ProgramDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.program_service.delete_program(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get program with details
pub async fn get_program_with_details(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ProgramWithDetails>>> {
    let program = state
        .program_service
        .get_program_with_details(id.into())
        .await?
        .ok_or(ApiError::NotFound("Program not found".into()))?;
    Ok(Json(ApiResponse::success(program)))
}

/// Get program courses
pub async fn get_courses(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Course>>>> {
    let courses = state.program_service.get_courses(id.into()).await?;
    Ok(Json(ApiResponse::success(courses)))
}

/// Get program students
pub async fn get_students(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Student>>>> {
    if !state.has_permission(&[auth_user.role], Permission::StudentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let students = state.program_service.get_students(id.into()).await?;
    Ok(Json(ApiResponse::success(students)))
}
