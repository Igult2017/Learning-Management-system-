//! Course Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::course::*;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;
use crate::common::*;

/// List courses
pub async fn list_courses(
    State(state): State<crate::state::AppState>,
    ValidatedQuery(params): ValidatedQuery<CourseListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Course>>>> {
    let courses = state.course_service.list_courses(params).await?;
    Ok(Json(ApiResponse::success(courses)))
}

/// Get course by ID
pub async fn get_course(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Course>>> {
    let course = state
        .course_service
        .get_course(id.into())
        .await?
        .ok_or(ApiError::NotFound("Course not found".into()))?;
    Ok(Json(ApiResponse::success(course)))
}

/// Get course with details
pub async fn get_course_details(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseDetails>>> {
    let details = state
        .course_service
        .get_course_with_details(id.into())
        .await?
        .ok_or(ApiError::NotFound("Course not found".into()))?;
    Ok(Json(ApiResponse::success(details)))
}

/// Create course
pub async fn create_course(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateCourseCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Course>>)> {
    let course = state.course_service.create_course(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(course))))
}

/// Update course
pub async fn update_course(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateCourseCommand>,
) -> ApiResult<Json<ApiResponse<Course>>> {
    let course = state.course_service.update_course(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(course)))
}

/// Delete course
pub async fn delete_course(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    state.course_service.delete_course(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish course
pub async fn publish_course(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Course>>> {
    let course = state.course_service.publish_course(id.into()).await?;
    Ok(Json(ApiResponse::success(course)))
}

/// Archive course
pub async fn archive_course(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Course>>> {
    let course = state.course_service.archive_course(id.into()).await?;
    Ok(Json(ApiResponse::success(course)))
}

/// Assign lecturer to course
pub async fn assign_lecturer(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AssignLecturerCommand>,
) -> ApiResult<Json<ApiResponse<LecturerCourseAssignment>>> {
    let assignment = state.course_service.assign_lecturer(cmd).await?;
    Ok(Json(ApiResponse::success(assignment)))
}

/// Unassign lecturer
pub async fn unassign_lecturer(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(assignment_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    state
        .course_service
        .unassign_lecturer(assignment_id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get course assignments
pub async fn get_assignments(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<LecturerCourseAssignment>>>> {
    // Implementation would use assignment service
    unimplemented!()
}

/// Get course enrollments
pub async fn get_enrollments(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<CourseEnrollment>>>> {
    // Implementation would use enrollment service
    unimplemented!()
}
