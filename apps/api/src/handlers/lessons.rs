//! Lesson Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::course::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// Create lesson
pub async fn create_lesson(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateLessonCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Lesson>>)> {
    if !state.has_permission(&[auth_user.role], Permission::LessonCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lesson = state.lesson_service.create_lesson(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(lesson))))
}

/// Get lesson
pub async fn get_lesson(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Lesson>>> {
    let lesson = state
        .lesson_service
        .get_lesson(id.into())
        .await?
        .ok_or(ApiError::NotFound("Lesson not found".into()))?;
    Ok(Json(ApiResponse::success(lesson)))
}

/// Get lesson with content
pub async fn get_lesson_content(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<LessonContent>>> {
    let content = state
        .lesson_service
        .get_lesson_with_content(id.into())
        .await?
        .ok_or(ApiError::NotFound("Lesson not found".into()))?;
    Ok(Json(ApiResponse::success(content)))
}

/// Update lesson
pub async fn update_lesson(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateLessonCommand>,
) -> ApiResult<Json<ApiResponse<Lesson>>> {
    if !state.has_permission(&[auth_user.role], Permission::LessonUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lesson = state.lesson_service.update_lesson(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(lesson)))
}

/// Delete lesson
pub async fn delete_lesson(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::LessonDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.lesson_service.delete_lesson(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Reorder lessons
pub async fn reorder_lessons(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(module_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ReorderLessonsCommand>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::LessonUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .lesson_service
        .reorder_lessons(module_id.into(), cmd.lesson_ids)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish lesson
pub async fn publish_lesson(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Lesson>>> {
    if !state.has_permission(&[auth_user.role], Permission::LessonPublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let lesson = state.lesson_service.publish_lesson(id.into()).await?;
    Ok(Json(ApiResponse::success(lesson)))
}

/// Get module lessons
pub async fn get_module_lessons(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(module_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Lesson>>>> {
    let lessons = state
        .lesson_service
        .get_module_lessons(module_id.into())
        .await?;
    Ok(Json(ApiResponse::success(lessons)))
}

/// Complete lesson
pub async fn complete_lesson(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<CompleteLessonCommand>,
) -> ApiResult<Json<ApiResponse<LessonProgress>>> {
    if !state.has_permission(&[auth_user.role], Permission::LessonComplete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let progress = state
        .lesson_service
        .complete_lesson(auth_user.id, id.into())
        .await?;
    Ok(Json(ApiResponse::success(progress)))
}

/// Get student progress
pub async fn get_student_progress(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<LessonProgress>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::LessonRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let progress = state
        .lesson_service
        .get_student_progress(student_id.into(), id.into())
        .await?;
    Ok(Json(ApiResponse::success(progress)))
}

use domain::value_objects::EntityId;
/// Reorder lessons command
use serde::{Deserialize, Serialize};
use crate::common::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderLessonsCommand {
    pub lesson_ids: Vec<EntityId>,
}

/// Complete lesson command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteLessonCommand {
    pub student_id: EntityId,
}
