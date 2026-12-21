//! Announcement Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::course::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;

/// List announcements
pub async fn list_announcements(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<AnnouncementListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<CourseAnnouncement>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AnnouncementRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let announcements = state
        .announcement_service
        .list_announcements(params)
        .await?;
    Ok(Json(ApiResponse::success(announcements)))
}

/// Get announcement
pub async fn get_announcement(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseAnnouncement>>> {
    let announcement = state
        .announcement_service
        .get_announcement(id.into())
        .await?
        .ok_or(ApiError::NotFound("Announcement not found".into()))?;
    Ok(Json(ApiResponse::success(announcement)))
}

/// Create announcement
pub async fn create_announcement(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateAnnouncementCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<CourseAnnouncement>>)> {
    if !state.has_permission(&[auth_user.role], Permission::AnnouncementCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let announcement = state.announcement_service.create_announcement(cmd).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(announcement)),
    ))
}

/// Update announcement
pub async fn update_announcement(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateAnnouncementCommand>,
) -> ApiResult<Json<ApiResponse<CourseAnnouncement>>> {
    if !state.has_permission(&[auth_user.role], Permission::AnnouncementUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let announcement = state
        .announcement_service
        .update_announcement(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(announcement)))
}

/// Delete announcement
pub async fn delete_announcement(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::AnnouncementDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .announcement_service
        .delete_announcement(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish announcement
pub async fn publish_announcement(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseAnnouncement>>> {
    if !state.has_permission(&[auth_user.role], Permission::AnnouncementPublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let announcement = state
        .announcement_service
        .publish_announcement(id.into())
        .await?;
    Ok(Json(ApiResponse::success(announcement)))
}

/// Get course announcements
pub async fn get_course_announcements(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<Pagination>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<CourseAnnouncement>>>> {
    let announcements = state
        .announcement_service
        .get_course_announcements(course_id.into())
        .await?;
    // Convert to paginated
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        announcements,
        0,
        Pagination::default(),
    ))))
}

// Announcement list params
use api_common::pagination::Pagination;
use api_common::responses::ApiResponse;
use application::services::course::*;
use domain::errors::{DomainError, DomainResult};
use domain::value_objects::EntityId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnnouncementListParams {
    pub pagination: Pagination,
    pub filters: AnnouncementFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AnnouncementFilters {
    pub course_id: Option<EntityId>,
    pub is_published: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}
