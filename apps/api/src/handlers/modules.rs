//! Module Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::course::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// Create module
pub async fn create_module(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateModuleCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<CourseModule>>)> {
    if !state.has_permission(&[auth_user.role], Permission::ModuleCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let module = state.module_service.create_module(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(module))))
}

/// Get module
pub async fn get_module(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseModule>>> {
    let module = state
        .module_service
        .get_module(id.into())
        .await?
        .ok_or(ApiError::NotFound("Module not found".into()))?;
    Ok(Json(ApiResponse::success(module)))
}

/// Update module
pub async fn update_module(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateModuleCommand>,
) -> ApiResult<Json<ApiResponse<CourseModule>>> {
    if !state.has_permission(&[auth_user.role], Permission::ModuleUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let module = state.module_service.update_module(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(module)))
}

/// Delete module
pub async fn delete_module(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ModuleDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.module_service.delete_module(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Reorder modules
pub async fn reorder_modules(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ReorderModulesCommand>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::ModuleUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .module_service
        .reorder_modules(course_id.into(), cmd.module_ids)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish module
pub async fn publish_module(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseModule>>> {
    if !state.has_permission(&[auth_user.role], Permission::ModulePublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let module = state.module_service.publish_module(id.into()).await?;
    Ok(Json(ApiResponse::success(module)))
}

/// Get course modules
pub async fn get_course_modules(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<CourseModule>>>> {
    let modules = state
        .module_service
        .get_course_modules(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(modules)))
}

use domain::value_objects::EntityId;
/// Reorder modules command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderModulesCommand {
    pub module_ids: Vec<EntityId>,
}
