//! Calendar Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::deadline::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// Get student calendar
pub async fn get_student_calendar(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<CalendarParams>,
) -> ApiResult<Json<ApiResponse<AcademicCalendar>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::CalendarRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let calendar = state
        .calendar_service
        .get_student_calendar(student_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(calendar)))
}

/// Get lecturer calendar
pub async fn get_lecturer_calendar(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(lecturer_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<CalendarParams>,
) -> ApiResult<Json<ApiResponse<AcademicCalendar>>> {
    if !state.has_permission(&[auth_user.role], Permission::CalendarRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let calendar = state
        .calendar_service
        .get_lecturer_calendar(lecturer_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(calendar)))
}

/// Get course calendar
pub async fn get_course_calendar(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<CalendarParams>,
) -> ApiResult<Json<ApiResponse<AcademicCalendar>>> {
    let calendar = state
        .calendar_service
        .get_course_calendar(course_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(calendar)))
}

/// Add academic event
pub async fn add_event(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateAcademicEventCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<AcademicEvent>>)> {
    if !state.has_permission(&[auth_user.role], Permission::CalendarCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let event = state.calendar_service.add_academic_event(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(event))))
}

/// Update academic event
pub async fn update_event(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateAcademicEventCommand>,
) -> ApiResult<Json<ApiResponse<AcademicEvent>>> {
    if !state.has_permission(&[auth_user.role], Permission::CalendarUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let event = state
        .calendar_service
        .update_academic_event(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(event)))
}

/// Delete academic event
pub async fn delete_event(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::CalendarDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .calendar_service
        .delete_academic_event(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
