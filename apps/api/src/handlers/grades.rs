//! Grade Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::grade::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// Calculate course grade
pub async fn calculate_course_grade(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(enrollment_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<GradeCalculation>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let grade = state
        .grading_service
        .calculate_course_grade(enrollment_id.into())
        .await?;
    Ok(Json(ApiResponse::success(grade)))
}

/// Publish grades
pub async fn publish_grades(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::GradePublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .grading_service
        .publish_grades(course_id.into(), auth_user.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Approve results
pub async fn approve_results(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ResultApproval>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let approval = state
        .grading_service
        .approve_results(course_id.into(), auth_user.id)
        .await?;
    Ok(Json(ApiResponse::success(approval)))
}

/// Reject results
pub async fn reject_results(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<RejectResultsCommand>,
) -> ApiResult<Json<ApiResponse<ResultApproval>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let approval = state
        .grading_service
        .reject_results(course_id.into(), auth_user.id, cmd.reason)
        .await?;
    Ok(Json(ApiResponse::success(approval)))
}

/// Get student grades
pub async fn get_student_grades(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(semester_id): ValidatedQuery<Option<uuid::Uuid>>,
) -> ApiResult<Json<ApiResponse<Vec<StudentGrade>>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::GradeRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let grades = state
        .grading_service
        .get_student_grades(student_id.into(), semester_id.0.map(|s| s.into()))
        .await?;
    Ok(Json(ApiResponse::success(grades)))
}

/// Get course grades
pub async fn get_course_grades(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(semester_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<StudentGrade>>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let grades = state
        .grading_service
        .get_course_grades(course_id.into(), semester_id.into())
        .await?;
    Ok(Json(ApiResponse::success(grades)))
}

/// Generate transcript
pub async fn generate_transcript(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Transcript>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::GradeRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let transcript = state
        .grading_service
        .generate_transcript(student_id.into())
        .await?;
    Ok(Json(ApiResponse::success(transcript)))
}

/// Update grade
pub async fn update_grade(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(enrollment_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateGradeCommand>,
) -> ApiResult<Json<ApiResponse<GradeCalculation>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let grade = state
        .grading_service
        .update_grade(enrollment_id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(grade)))
}

/// Get grade distribution
pub async fn get_distribution(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<GradeDistribution>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let distribution = state
        .grading_service
        .get_grade_distribution(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(distribution)))
}

/// Get class statistics
pub async fn get_statistics(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(semester_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ClassStatistics>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let stats = state
        .grading_service
        .get_class_statistics(course_id.into(), semester_id.into())
        .await?;
    Ok(Json(ApiResponse::success(stats)))
}

/// Export grades
pub async fn export_grades(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(format): ValidatedQuery<ExportFormat>,
) -> ApiResult<Json<ApiResponse<Vec<u8>>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let data = state
        .grading_service
        .export_grades(course_id.into(), format.0)
        .await?;
    Ok(Json(ApiResponse::success(data)))
}

/// Import grades
pub async fn import_grades(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ImportGradesCommand>,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if !state.has_permission(&[auth_user.role], Permission::GradeUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state
        .grading_service
        .import_grades(course_id.into(), cmd.data, cmd.format)
        .await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Validate grading scheme
pub async fn validate_scheme(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<GradingSchemeValidation>>> {
    let validation = state
        .grading_service
        .validate_grading_scheme(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(validation)))
}

use domain::value_objects::EntityId;
/// Reject results command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectResultsCommand {
    pub reason: String,
}

/// Import grades command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportGradesCommand {
    pub data: Vec<u8>,
    pub format: ExportFormat,
}
