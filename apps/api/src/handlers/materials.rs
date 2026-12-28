//! Material Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::course::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// Create material
pub async fn create_material(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateMaterialCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<LearningMaterial>>)> {
    if !state.has_permission(&[auth_user.role], Permission::MaterialCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let material = state.material_service.create_material(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(material))))
}

/// Get material
pub async fn get_material(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<LearningMaterial>>> {
    let material = state
        .material_service
        .get_material(id.into())
        .await?
        .ok_or(ApiError::NotFound("Material not found".into()))?;
    Ok(Json(ApiResponse::success(material)))
}

/// Update material
pub async fn update_material(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateMaterialCommand>,
) -> ApiResult<Json<ApiResponse<LearningMaterial>>> {
    if !state.has_permission(&[auth_user.role], Permission::MaterialUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let material = state
        .material_service
        .update_material(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(material)))
}

/// Delete material
pub async fn delete_material(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::MaterialDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.material_service.delete_material(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get lesson materials
pub async fn get_lesson_materials(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(lesson_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<LearningMaterial>>>> {
    let materials = state
        .material_service
        .get_lesson_materials(lesson_id.into())
        .await?;
    Ok(Json(ApiResponse::success(materials)))
}

/// Get course materials
pub async fn get_course_materials(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<LearningMaterial>>>> {
    let materials = state
        .material_service
        .get_course_materials(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(materials)))
}
