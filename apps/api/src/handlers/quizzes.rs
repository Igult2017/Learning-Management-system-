//! Quiz Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::examination::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// List quizzes
pub async fn list_quizzes(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<QuizListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Quiz>>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let quizzes = state.quiz_service.list_quizzes(params).await?;
    Ok(Json(ApiResponse::success(quizzes)))
}

/// Get quiz by ID
pub async fn get_quiz(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<QuizDetails>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let quiz = state
        .quiz_service
        .get_quiz_with_details(id.into())
        .await?
        .ok_or(ApiError::NotFound("Quiz not found".into()))?;
    Ok(Json(ApiResponse::success(quiz)))
}

/// Create quiz
pub async fn create_quiz(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateQuizCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Quiz>>)> {
    if !state.has_permission(&[auth_user.role], Permission::QuizCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let quiz = state.quiz_service.create_quiz(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(quiz))))
}

/// Update quiz
pub async fn update_quiz(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateQuizCommand>,
) -> ApiResult<Json<ApiResponse<Quiz>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let quiz = state.quiz_service.update_quiz(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(quiz)))
}

/// Delete quiz
pub async fn delete_quiz(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::QuizDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.quiz_service.delete_quiz(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish quiz
pub async fn publish_quiz(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Quiz>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizPublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let quiz = state.quiz_service.publish_quiz(id.into()).await?;
    Ok(Json(ApiResponse::success(quiz)))
}

/// Close quiz
pub async fn close_quiz(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Quiz>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let quiz = state.quiz_service.close_quiz(id.into()).await?;
    Ok(Json(ApiResponse::success(quiz)))
}

/// Add question
pub async fn add_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AddQuizQuestionCommand>,
) -> ApiResult<Json<ApiResponse<QuizQuestion>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state.quiz_service.add_question(cmd).await?;
    Ok(Json(ApiResponse::success(question)))
}

/// Update question
pub async fn update_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(question_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateQuizQuestionCommand>,
) -> ApiResult<Json<ApiResponse<QuizQuestion>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state
        .quiz_service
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
    if !state.has_permission(&[auth_user.role], Permission::QuizUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .quiz_service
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
    if !state.has_permission(&[auth_user.role], Permission::QuizUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .quiz_service
        .reorder_questions(id.into(), cmd.question_ids)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Start quiz attempt
pub async fn start_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<StartQuizAttemptCommand>,
) -> ApiResult<Json<ApiResponse<QuizAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizAttempt) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state.quiz_service.start_attempt(cmd).await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Save answer
pub async fn save_answer(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<SaveQuizAnswerCommand>,
) -> ApiResult<Json<ApiResponse<QuizAnswer>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizAttempt) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let answer = state.quiz_service.save_answer(cmd).await?;
    Ok(Json(ApiResponse::success(answer)))
}

/// Submit attempt
pub async fn submit_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<SubmitQuizAttemptCommand>,
) -> ApiResult<Json<ApiResponse<QuizAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizAttempt) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state.quiz_service.submit_attempt(cmd).await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Get attempt
pub async fn get_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(attempt_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<QuizAttempt>>> {
    let attempt = state
        .quiz_service
        .get_attempt(attempt_id.into())
        .await?
        .ok_or(ApiError::NotFound("Attempt not found".into()))?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Get quiz attempts
pub async fn get_attempts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<AttemptListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<QuizAttempt>>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempts = state.quiz_service.get_attempts(id.into(), params).await?;
    Ok(Json(ApiResponse::success(attempts)))
}

/// Grade attempt
pub async fn grade_attempt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(attempt_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<QuizAttempt>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuizGrade) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attempt = state.quiz_service.grade_attempt(attempt_id.into()).await?;
    Ok(Json(ApiResponse::success(attempt)))
}

/// Publish results
pub async fn publish_results(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::QuizGrade) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.quiz_service.publish_results(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

use domain::value_objects::EntityId;
/// Reorder questions command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderQuestionsCommand {
    pub question_ids: Vec<EntityId>,
}
