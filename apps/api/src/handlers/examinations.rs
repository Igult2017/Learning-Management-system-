//! Examination Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::examination::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// List examinations
pub async fn list_examinations(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ExaminationListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Examination>>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let exams = state.examination_service.list_examinations(params).await?;
    Ok(Json(ApiResponse::success(exams)))
}

/// Get examination by ID
pub async fn get_examination(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ExaminationDetails>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let exam = state
        .examination_service
        .get_examination_with_details(id.into())
        .await?
        .ok_or(ApiError::NotFound("Examination not found".into()))?;
    Ok(Json(ApiResponse::success(exam)))
}

/// Create examination
pub async fn create_examination(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateExaminationCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Examination>>)> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let exam = state.examination_service.create_examination(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(exam))))
}

/// Update examination
pub async fn update_examination(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateExaminationCommand>,
) -> ApiResult<Json<ApiResponse<Examination>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let exam = state
        .examination_service
        .update_examination(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(exam)))
}

/// Delete examination
pub async fn delete_examination(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .examination_service
        .delete_examination(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish examination
pub async fn publish_examination(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Examination>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationPublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let exam = state
        .examination_service
        .publish_examination(id.into())
        .await?;
    Ok(Json(ApiResponse::success(exam)))
}

/// Cancel examination
pub async fn cancel_examination(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Examination>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let exam = state
        .examination_service
        .cancel_examination(id.into())
        .await?;
    Ok(Json(ApiResponse::success(exam)))
}

/// Add question
pub async fn add_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AddExaminationQuestionCommand>,
) -> ApiResult<Json<ApiResponse<ExaminationQuestion>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state.examination_service.add_question(cmd).await?;
    Ok(Json(ApiResponse::success(question)))
}

/// Update question
pub async fn update_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(question_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateExaminationQuestionCommand>,
) -> ApiResult<Json<ApiResponse<ExaminationQuestion>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state
        .examination_service
        .update_question(question_id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(question)))
}

/// Delete question
pub async fn delete_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(question_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .examination_service
        .delete_question(question_id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Reorder questions
pub async fn reorder_questions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ReorderQuestionsCommand>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .examination_service
        .reorder_questions(id.into(), cmd.question_ids)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Start examination attempt
pub async fn start_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<StartExaminationAttemptCommand>,
) -> ApiResult<Json<ApiResponse<ExaminationAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationAttempt) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state.examination_service.start_attempt(cmd).await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Save answer
pub async fn save_answer(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<SaveAnswerCommand>,
) -> ApiResult<Json<ApiResponse<StudentAnswer>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationAttempt) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let answer = state.examination_service.save_answer(cmd).await?;
    Ok(Json(ApiResponse::success(answer)))
}

/// Submit attempt
pub async fn submit_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<SubmitExaminationAttemptCommand>,
) -> ApiResult<Json<ApiResponse<ExaminationAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationAttempt) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state.examination_service.submit_attempt(cmd).await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Auto-submit attempt
pub async fn auto_submit(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(attempt_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ExaminationAttempt>>> {
    // System auto-submit
    let attempt = state
        .examination_service
        .auto_submit_attempt(attempt_id.into())
        .await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Get attempt
pub async fn get_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(attempt_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ExaminationAttempt>>> {
    let attempt = state
        .examination_service
        .get_attempt(attempt_id.into())
        .await?
        .ok_or(ApiError::NotFound("Attempt not found".into()))?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Get student attempts
pub async fn get_student_attempts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttemptListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<ExaminationAttempt>>>> {
    let attempts = state
        .examination_service
        .get_student_attempts(auth_user.id, id.into())
        .await?;
    // Convert to paginated
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        attempts,
        0,
        Pagination::default(),
    ))))
}

/// Get examination attempts
pub async fn get_examination_attempts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttemptListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<ExaminationAttempt>>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempts = state
        .examination_service
        .get_examination_attempts(id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(attempts)))
}

/// Grade attempt
pub async fn grade_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(attempt_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<GradeExaminationAttemptCommand>,
) -> ApiResult<Json<ApiResponse<ExaminationAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationGrade) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state.examination_service.grade_attempt(cmd).await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Publish results
pub async fn publish_results(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationGrade) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.examination_service.publish_results(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get examination statistics
pub async fn get_statistics(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<ExaminationStatistics>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let stats = state
        .examination_service
        .get_examination_statistics(id.into())
        .await?;
    Ok(Json(ApiResponse::success(stats)))
}

/// Extend attempt time
pub async fn extend_time(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(attempt_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ExtendTimeCommand>,
) -> ApiResult<Json<ApiResponse<ExaminationAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state
        .examination_service
        .extend_attempt_time(attempt_id.into(), cmd.additional_minutes)
        .await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Get availability
pub async fn get_availability(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<AvailabilityInfo>>> {
    let info = state
        .examination_service
        .is_examination_available(id.into(), student_id.into())
        .await?;
    Ok(Json(ApiResponse::success(info)))
}

use domain::value_objects::EntityId;
/// Reorder questions command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderQuestionsCommand {
    pub question_ids: Vec<EntityId>,
}

/// Extend time command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtendTimeCommand {
    pub additional_minutes: u16,
}
