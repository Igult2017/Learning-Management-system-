//! Question Bank Handlers - standalone questions and question bank management

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    responses::ApiResponse,
};
use application::services::auth::Permission;
use application::services::question_bank::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// List questions with filtering
pub async fn list_questions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<QuestionListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<domain::entities::Question>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankRead,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let questions = state
        .question_service
        .list_questions(params)
        .await?;
    Ok(Json(ApiResponse::success(questions)))
}

/// Create a new question
pub async fn create_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateQuestionCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<domain::entities::Question>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankCreate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state.question_service.create_question(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(question))))
}

/// Get a single question
pub async fn get_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<domain::entities::Question>>> {
    let question = state
        .question_service
        .get_question(id.into())
        .await?
        .ok_or(ApiError::NotFound("Question not found".into()))?;
    Ok(Json(ApiResponse::success(question)))
}

/// Update a question
pub async fn update_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateQuestionCommand>,
) -> ApiResult<Json<ApiResponse<domain::entities::Question>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankUpdate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state
        .question_service
        .update_question(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(question)))
}

/// Delete a question
pub async fn delete_question(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankDelete,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.question_service.delete_question(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List question banks
pub async fn list_question_banks(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<application::common::QuestionBankListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<domain::entities::QuestionBank>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankRead,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let banks = state
        .question_library_service
        .list_banks(params)
        .await?;
    Ok(Json(ApiResponse::success(banks)))
}

/// Create a new question bank
pub async fn create_question_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateQuestionBankCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<domain::entities::QuestionBank>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankCreate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let bank = state.question_library_service.create_bank(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(bank))))
}

/// Get a single question bank
pub async fn get_question_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<domain::entities::QuestionBank>>> {
    let bank = state
        .question_library_service
        .get_bank(id.into())
        .await?
        .ok_or(ApiError::NotFound("Question bank not found".into()))?;
    Ok(Json(ApiResponse::success(bank)))
}

/// Update a question bank
pub async fn update_question_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateQuestionBankCommand>,
) -> ApiResult<Json<ApiResponse<domain::entities::QuestionBank>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankUpdate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let bank = state.question_library_service.update_bank(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(bank)))
}

/// Delete a question bank
pub async fn delete_question_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankDelete,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.question_library_service.delete_bank(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List questions in a bank
pub async fn list_questions_in_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(bank_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<domain::entities::Question>>>> {
    let questions = state
        .question_library_service
        .list_questions_in_bank(bank_id.into())
        .await?;
    Ok(Json(ApiResponse::success(questions)))
}

/// Add a question to a bank
pub async fn add_question_to_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(bank_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AddQuestionToBankCommand>,
) -> ApiResult<Json<ApiResponse<domain::entities::QuestionBankQuestion>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankUpdate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let link = state
        .question_library_service
        .add_question_to_bank(bank_id.into(), cmd.question_id, cmd.order_index)
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(link))))
}

/// Remove a question from a bank
pub async fn remove_question_from_bank(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath((bank_id, question_id)): ValidatedPath<(uuid::Uuid, uuid::Uuid)>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankUpdate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .question_library_service
        .remove_question_from_bank(bank_id.into(), question_id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Add question to library (make it reusable across courses)
pub async fn add_question_to_library(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<domain::entities::Question>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::QuestionBankUpdate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let question = state
        .question_service
        .add_to_library(id.into())
        .await?;
    Ok(Json(ApiResponse::success(question)))
}

use uuid::Uuid;
use crate::common::*;
