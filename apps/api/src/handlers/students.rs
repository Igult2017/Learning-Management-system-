//! Student Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::student::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List students
pub async fn list_students(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<StudentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Student>>>> {
    if !state.has_permission(&[auth_user.role], Permission::StudentList) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let students = state.student_service.list_students(params).await?;
    Ok(Json(ApiResponse::success(students)))
}

/// Create student
pub async fn create_student(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateStudentCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Student>>)> {
    if !state.has_permission(&[auth_user.role], Permission::StudentCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let student = state.student_service.create_student(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(student))))
}

/// Get student by ID
pub async fn get_student(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Student>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let student = state
        .student_service
        .get_student(id.into())
        .await?
        .ok_or(ApiError::NotFound("Student not found".into()))?;
    Ok(Json(ApiResponse::success(student)))
}

/// Get student by registration number
pub async fn get_student_by_registration(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(reg_number): ValidatedPath<String>,
) -> ApiResult<Json<ApiResponse<Student>>> {
    if !state.has_permission(&[auth_user.role], Permission::StudentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let reg_number = domain::value_objects::RegistrationNumber::new(reg_number)?;
    let student = state
        .student_service
        .get_student_by_registration(&reg_number)
        .await?
        .ok_or(ApiError::NotFound("Student not found".into()))?;
    Ok(Json(ApiResponse::success(student)))
}

/// Update student
pub async fn update_student(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateStudentCommand>,
) -> ApiResult<Json<ApiResponse<Student>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentUpdate)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let student = state.student_service.update_student(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(student)))
}

/// Delete student
pub async fn delete_student(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::StudentDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.student_service.delete_student(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get student enrollments
pub async fn get_enrollments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<Pagination>,
) -> ApiResult<Json<ApiResponse<Vec<CourseEnrollment>>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::EnrollmentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let enrollments = state
        .student_service
        .get_student_enrollments(id.into(), None)
        .await?;
    Ok(Json(ApiResponse::success(enrollments)))
}

/// Get student transcript
pub async fn get_transcript(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Transcript>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let transcript = state
        .student_service
        .get_student_transcript(id.into())
        .await?;
    Ok(Json(ApiResponse::success(transcript)))
}

/// Get student progress in a course
pub async fn get_progress(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<StudentProgress>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let progress = state
        .student_service
        .get_student_progress(id.into(), course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(progress)))
}

/// Enroll student in course
pub async fn enroll(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<EnrollStudentCommand>,
) -> ApiResult<Json<ApiResponse<CourseEnrollment>>> {
    if !state.has_permission(&[auth_user.role], Permission::StudentEnroll) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let enrollment = state.student_service.enroll_student(cmd).await?;
    Ok(Json(ApiResponse::success(enrollment)))
}

/// Drop course
pub async fn drop_course(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(enrollment_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<DropCourseCommand>,
) -> ApiResult<Json<ApiResponse<CourseEnrollment>>> {
    if auth_user.id != id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentDrop)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let enrollment = state
        .student_service
        .drop_student(enrollment_id.into(), cmd.reason)
        .await?;
    Ok(Json(ApiResponse::success(enrollment)))
}

/// Update student status
pub async fn update_status(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateStudentStatusCommand>,
) -> ApiResult<Json<ApiResponse<Student>>> {
    if !state.has_permission(&[auth_user.role], Permission::StudentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let student = state
        .student_service
        .update_student_status(id.into(), cmd.status)
        .await?;
    Ok(Json(ApiResponse::success(student)))
}
