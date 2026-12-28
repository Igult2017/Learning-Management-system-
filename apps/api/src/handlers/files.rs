//! File Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::file::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// Upload file
pub async fn upload_file(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<UploadFileCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<StoredFile>>)> {
    if !state.has_permission(&[auth_user.role], Permission::FileUpload) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    // Validate file
    application::services::file::validate_file_upload(
        &cmd.file_name,
        &cmd.content_type,
        cmd.file_size,
        cmd.file_type,
    )?;

    let file = state.file_service.upload_file(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(file))))
}

/// Upload multiple files
pub async fn upload_multiple(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<UploadMultipleFilesCommand>,
) -> ApiResult<Json<ApiResponse<Vec<StoredFile>>>> {
    if !state.has_permission(&[auth_user.role], Permission::FileUpload) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let files = state.file_service.upload_multiple_files(cmd).await?;
    Ok(Json(ApiResponse::success(files)))
}

/// Get file
pub async fn get_file(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<StoredFile>>> {
    let file = state
        .file_service
        .get_file(id.into())
        .await?
        .ok_or(ApiError::NotFound("File not found".into()))?;
    Ok(Json(ApiResponse::success(file)))
}

/// Get file metadata
pub async fn get_file_metadata(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<domain::value_objects::FileMetadata>>> {
    let metadata = state.file_service.get_file_metadata(id.into()).await?;
    Ok(Json(ApiResponse::success(metadata)))
}

/// Delete file
pub async fn delete_file(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::FileDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.file_service.delete_file(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get download URL
pub async fn get_download_url(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(expires_in): ValidatedQuery<Option<u64>>,
) -> ApiResult<Json<ApiResponse<String>>> {
    let url = state
        .file_service
        .get_file_download_url(id.into(), expires_in.0)
        .await?;
    Ok(Json(ApiResponse::success(url)))
}

/// Get upload URL
pub async fn get_upload_url(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<GetUploadUrlCommand>,
) -> ApiResult<Json<ApiResponse<UploadUrlResponse>>> {
    if !state.has_permission(&[auth_user.role], Permission::FileUpload) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let response = state.file_service.get_file_upload_url(cmd).await?;
    Ok(Json(ApiResponse::success(response)))
}

/// List files
pub async fn list_files(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<FileListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<StoredFile>>>> {
    if !state.has_permission(&[auth_user.role], Permission::FileRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let files = state.file_service.list_files(params).await?;
    Ok(Json(ApiResponse::success(files)))
}

/// Get usage stats
pub async fn get_usage_stats(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<FileUsageStats>>> {
    if !state.has_permission(&[auth_user.role], Permission::FileRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let stats = state.file_service.get_file_usage_stats().await?;
    Ok(Json(ApiResponse::success(stats)))
}

/// Verify file integrity
pub async fn verify_integrity(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<bool>>> {
    let valid = state.file_service.verify_file_integrity(id.into()).await?;
    Ok(Json(ApiResponse::success(valid)))
}

/// Move file
pub async fn move_file(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<MoveFileCommand>,
) -> ApiResult<Json<ApiResponse<StoredFile>>> {
    if !state.has_permission(&[auth_user.role], Permission::FileUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let file = state
        .file_service
        .move_file(id.into(), cmd.new_path)
        .await?;
    Ok(Json(ApiResponse::success(file)))
}

/// Copy file
pub async fn copy_file(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<CopyFileCommand>,
) -> ApiResult<Json<ApiResponse<StoredFile>>> {
    if !state.has_permission(&[auth_user.role], Permission::FileUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let file = state
        .file_service
        .copy_file(id.into(), cmd.new_path)
        .await?;
    Ok(Json(ApiResponse::success(file)))
}

use domain::value_objects::EntityId;
/// Move file command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveFileCommand {
    pub new_path: String,
}

/// Copy file command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyFileCommand {
    pub new_path: String,
}
