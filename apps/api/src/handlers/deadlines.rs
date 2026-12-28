//! Deadline Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::deadline::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// List deadlines
pub async fn list_deadlines(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<DeadlineListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Deadline>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let deadlines = state.deadline_service.list_deadlines(params).await?;
    Ok(Json(ApiResponse::success(deadlines)))
}

/// Get deadline by ID
pub async fn get_deadline(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Deadline>>> {
    let deadline = state
        .deadline_service
        .get_deadline(id.into())
        .await?
        .ok_or(ApiError::NotFound("Deadline not found".into()))?;
    Ok(Json(ApiResponse::success(deadline)))
}

/// Create deadline
pub async fn create_deadline(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateDeadlineCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Deadline>>)> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let deadline = state.deadline_service.create_deadline(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(deadline))))
}

/// Update deadline
pub async fn update_deadline(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateDeadlineCommand>,
) -> ApiResult<Json<ApiResponse<Deadline>>> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let deadline = state
        .deadline_service
        .update_deadline(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(deadline)))
}

/// Delete deadline
pub async fn delete_deadline(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.deadline_service.delete_deadline(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get upcoming deadlines for student
pub async fn get_upcoming(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(days): ValidatedQuery<u32>,
) -> ApiResult<Json<ApiResponse<Vec<DeadlineInfo>>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::DeadlineRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let deadlines = state
        .deadline_service
        .get_upcoming_deadlines(student_id.into(), days.0)
        .await?;
    Ok(Json(ApiResponse::success(deadlines)))
}

/// Get course deadlines
pub async fn get_course_deadlines(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<DeadlineInfo>>>> {
    let deadlines = state
        .deadline_service
        .get_course_deadlines(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(deadlines)))
}

/// Request extension
pub async fn request_extension(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<RequestExtensionCommand>,
) -> ApiResult<Json<ApiResponse<DeadlineExtension>>> {
    let extension = state.deadline_service.request_extension(cmd).await?;
    Ok(Json(ApiResponse::success(extension)))
}

/// Approve extension
pub async fn approve_extension(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(extension_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<DeadlineExtension>>> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineExtend) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let extension = state
        .deadline_service
        .approve_extension(extension_id.into(), auth_user.id)
        .await?;
    Ok(Json(ApiResponse::success(extension)))
}

/// Reject extension
pub async fn reject_extension(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(extension_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<RejectExtensionCommand>,
) -> ApiResult<Json<ApiResponse<DeadlineExtension>>> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineExtend) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let extension = state
        .deadline_service
        .reject_extension(extension_id.into(), auth_user.id, cmd.reason)
        .await?;
    Ok(Json(ApiResponse::success(extension)))
}

/// Get pending extensions
pub async fn get_pending_extensions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ExtensionListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DeadlineExtension>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let extensions = state.deadline_service.get_pending_extensions(None).await?;
    // Convert to paginated
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        extensions,
        0,
        Pagination::default(),
    ))))
}

use domain::value_objects::EntityId;
/// Reject extension command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectExtensionCommand {
    pub reason: String,
}
