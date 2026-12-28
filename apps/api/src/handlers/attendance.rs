//! Attendance Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::attendance::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// Record attendance
pub async fn record_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<RecordAttendanceCommand>,
) -> ApiResult<Json<ApiResponse<AttendanceRecord>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRecord) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let record = state.attendance_service.record_attendance(cmd).await?;
    Ok(Json(ApiResponse::success(record)))
}

/// Bulk record attendance
pub async fn bulk_record_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<BulkRecordAttendanceCommand>,
) -> ApiResult<Json<ApiResponse<Vec<AttendanceRecord>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRecord) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let records = state.attendance_service.bulk_record_attendance(cmd).await?;
    Ok(Json(ApiResponse::success(records)))
}

/// Get attendance record
pub async fn get_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<AttendanceRecord>>> {
    let record = state
        .attendance_service
        .get_attendance(id.into())
        .await?
        .ok_or(ApiError::NotFound("Attendance record not found".into()))?;
    Ok(Json(ApiResponse::success(record)))
}

/// Update attendance
pub async fn update_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateAttendanceCommand>,
) -> ApiResult<Json<ApiResponse<AttendanceRecord>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRecord) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let record = state
        .attendance_service
        .update_attendance(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(record)))
}

/// Delete attendance
pub async fn delete_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRecord) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .attendance_service
        .delete_attendance(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List attendance
pub async fn list_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<AttendanceListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<AttendanceRecord>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attendance = state.attendance_service.list_attendance(params).await?;
    Ok(Json(ApiResponse::success(attendance)))
}

/// Get student attendance
pub async fn get_student_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttendanceDateRangeParams>,
) -> ApiResult<Json<ApiResponse<Vec<AttendanceRecord>>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::AttendanceRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attendance = state
        .attendance_service
        .get_student_attendance(student_id.into(), course_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(attendance)))
}

/// Get course attendance
pub async fn get_course_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(date): ValidatedPath<String>,
) -> ApiResult<Json<ApiResponse<Vec<AttendanceRecord>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let date = chrono::NaiveDate::parse_from_str(&date.0, "%Y-%m-%d")
        .map_err(|_| ApiError::BadRequest("Invalid date format".into()))?;

    let attendance = state
        .attendance_service
        .get_course_attendance(course_id.into(), date)
        .await?;
    Ok(Json(ApiResponse::success(attendance)))
}

/// Get student attendance summary
pub async fn get_student_summary(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttendanceDateRangeParams>,
) -> ApiResult<Json<ApiResponse<AttendanceSummary>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::AttendanceRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let summary = state
        .attendance_service
        .get_student_attendance_summary(student_id.into(), course_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(summary)))
}

/// Get course attendance summary
pub async fn get_course_summary(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttendanceDateRangeParams>,
) -> ApiResult<Json<ApiResponse<CourseAttendanceSummary>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let summary = state
        .attendance_service
        .get_course_attendance_summary(course_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(summary)))
}

/// Get low attendance students
pub async fn get_low_attendance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(threshold): ValidatedQuery<domain::value_objects::Percentage>,
) -> ApiResult<Json<ApiResponse<Vec<LowAttendanceStudent>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let students = state
        .attendance_service
        .get_low_attendance_students(course_id.into(), threshold.0)
        .await?;
    Ok(Json(ApiResponse::success(students)))
}

/// Generate attendance report
pub async fn generate_report(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttendanceReportParams>,
) -> ApiResult<Json<ApiResponse<AttendanceReport>>> {
    if !state.has_permission(&[auth_user.role], Permission::AttendanceRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let report = state
        .attendance_service
        .generate_attendance_report(course_id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(report)))
}
