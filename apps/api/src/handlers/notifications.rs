//! Notification Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::notification::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List notifications
pub async fn list_notifications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<NotificationListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Notification>>>> {
    if auth_user.id != params.filters.user_id.unwrap_or_default()
        && !state.has_permission(&[auth_user.role], Permission::NotificationRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let notifications = state
        .notification_service
        .list_notifications(params)
        .await?;
    Ok(Json(ApiResponse::success(notifications)))
}

/// Create notification
pub async fn create_notification(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateNotificationCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Notification>>)> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let notification = state.notification_service.create_notification(cmd).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(notification)),
    ))
}

/// Bulk create notifications
pub async fn bulk_create_notifications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<BulkCreateNotificationCommand>,
) -> ApiResult<Json<ApiResponse<Vec<Notification>>>> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let notifications = state
        .notification_service
        .bulk_create_notifications(cmd)
        .await?;
    Ok(Json(ApiResponse::success(notifications)))
}

/// Get notification
pub async fn get_notification(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Notification>>> {
    let notification = state
        .notification_service
        .get_notification(id.into())
        .await?
        .ok_or(ApiError::NotFound("Notification not found".into()))?;
    Ok(Json(ApiResponse::success(notification)))
}

/// Mark as read
pub async fn mark_as_read(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Notification>>> {
    let notification = state.notification_service.mark_as_read(id.into()).await?;
    Ok(Json(ApiResponse::success(notification)))
}

/// Mark all as read
pub async fn mark_all_as_read(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<u32>>> {
    let count = state
        .notification_service
        .mark_all_as_read(auth_user.id)
        .await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Delete notification
pub async fn delete_notification(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    state
        .notification_service
        .delete_notification(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get unread count
pub async fn get_unread_count(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(user_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if auth_user.id != user_id.into()
        && !state.has_permission(&[auth_user.role], Permission::NotificationRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state
        .notification_service
        .get_unread_count(user_id.into())
        .await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Send deadline reminders
pub async fn send_deadline_reminders(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state.notification_service.send_deadline_reminders().await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Send exam reminders
pub async fn send_exam_reminders(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state
        .notification_service
        .send_examination_reminders()
        .await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Send grade notifications
pub async fn send_grade_notifications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state
        .notification_service
        .send_grade_notifications(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Send announcement notification
pub async fn send_announcement_notification(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(announcement_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state
        .notification_service
        .send_announcement_notification(announcement_id.into())
        .await?;
    Ok(Json(ApiResponse::success(count)))
}

/// Send custom notification
pub async fn send_custom_notification(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<SendCustomNotificationCommand>,
) -> ApiResult<Json<ApiResponse<u32>>> {
    if !state.has_permission(&[auth_user.role], Permission::NotificationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let count = state
        .notification_service
        .send_custom_notification(cmd)
        .await?;
    Ok(Json(ApiResponse::success(count)))
}
