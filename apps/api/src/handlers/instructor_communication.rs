//! Instructor Communication Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::common::{
    InstructorCommunication, InstructorCommunicationListParams, InstructorCommunicationTemplate,
    InstructorStudent, InstructorStudentListParams, PaginatedResult,
};
use application::services::instructor_communication::{
    CreateInstructorCommunicationTemplateCommand, InstructorCommunicationService,
    SendInstructorCommunicationCommand,
};
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List instructor's courses
pub async fn list_instructor_courses(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorStudentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorStudent>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    // For now, return empty - would need course service integration
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        params.pagination,
    ))))
}

/// List students for a specific course
pub async fn list_course_students(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<InstructorStudentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorStudent>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let students = state
        .instructor_communication_service
        .get_course_students(course_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(students)))
}

/// List all students for instructor
pub async fn list_all_instructor_students(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorStudentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorStudent>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let students = state
        .instructor_communication_service
        .get_all_instructor_students(auth_user.id, params)
        .await?;
    Ok(Json(ApiResponse::success(students)))
}

/// Send bulk communication to students
pub async fn send_communication(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<SendInstructorCommunicationCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<InstructorCommunication>>)> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let communication = state
        .instructor_communication_service
        .send_communication(auth_user.id, cmd)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(communication)),
    ))
}

/// List communication history
pub async fn list_communication_history(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorCommunicationListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorCommunication>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let history = state
        .instructor_communication_service
        .list_communication_history(auth_user.id, params)
        .await?;
    Ok(Json(ApiResponse::success(history)))
}

/// List templates
pub async fn list_templates(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorCommunicationListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorCommunicationTemplate>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let templates = state
        .instructor_communication_service
        .list_templates(auth_user.id, params)
        .await?;
    Ok(Json(ApiResponse::success(templates)))
}

/// Create template
pub async fn create_template(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateInstructorCommunicationTemplateCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<InstructorCommunicationTemplate>>)> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let template = state
        .instructor_communication_service
        .create_template(auth_user.id, cmd)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(template)),
    ))
}