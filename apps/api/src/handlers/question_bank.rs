//! Question Bank Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::examination::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// List questions
pub async fn list_questions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<QuestionBankListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<BankQuestion>>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuestionBankRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let questions = state.question_bank_service.list_questions(params).await?;
    Ok(Json(ApiResponse::success(questions)))
}

/// Get question
pub async fn get_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<BankQuestion>>> {
    let question = state
        .question_bank_service
        .get_question(id.into())
        .await?
        .ok_or(ApiError::NotFound("Question not found".into()))?;
    Ok(Json(ApiResponse::success(question)))
}

/// Create question
pub async fn create_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateBankQuestionCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<BankQuestion>>)> {
    if !state.has_permission(&[auth_user.role], Permission::QuestionBankCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state.question_bank_service.create_question(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(question))))
}

/// Update question
pub async fn update_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateBankQuestionCommand>,
) -> ApiResult<Json<ApiResponse<BankQuestion>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuestionBankUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state
        .question_bank_service
        .update_question(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(question)))
}

/// Delete question
pub async fn delete_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::QuestionBankDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .question_bank_service
        .delete_question(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Import questions to examination
pub async fn import_questions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(examination_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ImportQuestionsCommand>,
) -> ApiResult<Json<ApiResponse<Vec<ExaminationQuestion>>>> {
    if !state.has_permission(&[auth_user.role], Permission::ExaminationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let questions = state
        .question_bank_service
        .import_questions(examination_id.into(), cmd.question_ids)
        .await?;
    Ok(Json(ApiResponse::success(questions)))
}

/// Export questions from examination
pub async fn export_questions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(examination_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<BankQuestion>>>> {
    if !state.has_permission(&[auth_user.role], Permission::QuestionBankRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let questions = state
        .question_bank_service
        .export_questions(examination_id.into())
        .await?;
    Ok(Json(ApiResponse::success(questions)))
}

use domain::value_objects::EntityId;
/// Import questions command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportQuestionsCommand {
    pub question_ids: Vec<EntityId>,
}
