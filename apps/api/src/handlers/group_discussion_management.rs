//! Group and Discussion Handlers
//!
//! Provides REST endpoints for:
//! - Group creation and management (instructors create groups, add/remove members)
//! - Group discussions (create threads, post replies, edit posts)
//! - Discussion settings (reply limits, edit permissions, auto-lock)
//! - Late penalty configuration (penalties for late assignments)

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    responses::ApiResponse,
};
use application::services::group_discussion::*;
use axum::{extract::State, http::StatusCode, response::Json};
use domain::enums::GroupMemberRole;
use std::sync::Arc;

/*----------------------------------------------------------------------
 * Group Handlers
 *---------------------------------------------------------------------*/

/// List groups for a course or lesson
pub async fn list_groups(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<GroupListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Group>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let groups = state.group_service.list_groups(params).await?;
    Ok(Json(ApiResponse::success(groups)))
}

/// Create a new group
pub async fn create_group(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateGroupCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Group>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let group = state.group_service.create_group(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(group))))
}

/// Get a single group
pub async fn get_group(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Group>>> {
    let group = state
        .group_service
        .get_group(id.into())
        .await?
        .ok_or(ApiError::NotFound("Group not found".into()))?;
    Ok(Json(ApiResponse::success(group)))
}

/// Update a group
pub async fn update_group(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateGroupCommand>,
) -> ApiResult<Json<ApiResponse<Group>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let group = state.group_service.update_group(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(group)))
}

/// Delete a group
pub async fn delete_group(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.group_service.delete_group(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Add a member to a group
pub async fn add_group_member(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(group_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AddGroupMemberCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<GroupMember>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let member = state.group_service.add_member(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(member))))
}

/// Remove a member from a group
pub async fn remove_group_member(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath((group_id, student_id)): ValidatedPath<(uuid::Uuid, uuid::Uuid)>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .group_service
        .remove_member(group_id.into(), student_id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List members of a group
pub async fn list_group_members(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(group_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<GroupMember>>>> {
    let members = state.group_service.list_members(group_id.into()).await?;
    Ok(Json(ApiResponse::success(members)))
}

/*----------------------------------------------------------------------
 * Group Discussion Handlers
 *---------------------------------------------------------------------*/

/// List discussions for a group
pub async fn list_group_discussions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(group_id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<GroupDiscussionListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<GroupDiscussion>>>> {
    let discussions = state
        .group_discussion_service
        .list_discussions(params)
        .await?;
    Ok(Json(ApiResponse::success(discussions)))
}

/// Create a group discussion
pub async fn create_group_discussion(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateGroupDiscussionCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<GroupDiscussion>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let discussion = state.group_discussion_service.create_discussion(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(discussion))))
}

/// Get a group discussion
pub async fn get_group_discussion(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<GroupDiscussion>>> {
    let discussion = state
        .group_discussion_service
        .get_discussion(id.into())
        .await?
        .ok_or(ApiError::NotFound("Discussion not found".into()))?;
    Ok(Json(ApiResponse::success(discussion)))
}

/// Update a group discussion
pub async fn update_group_discussion(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateGroupDiscussionCommand>,
) -> ApiResult<Json<ApiResponse<GroupDiscussion>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let discussion = state
        .group_discussion_service
        .update_discussion(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(discussion)))
}

/// Delete a group discussion
pub async fn delete_group_discussion(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.group_discussion_service.delete_discussion(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Create a post in a discussion
pub async fn create_discussion_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(discussion_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<CreateGroupDiscussionPostCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<GroupDiscussionPost>>)> {
    let post = state
        .group_discussion_service
        .create_post(cmd)
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(post))))
}

/// Update a discussion post
pub async fn update_discussion_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath((discussion_id, post_id)): ValidatedPath<(uuid::Uuid, uuid::Uuid)>,
    ValidatedJson(cmd): ValidatedJson<UpdateGroupDiscussionPostCommand>,
) -> ApiResult<Json<ApiResponse<GroupDiscussionPost>>> {
    let post = state
        .group_discussion_service
        .update_post(post_id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(post)))
}

/// Delete a discussion post
pub async fn delete_discussion_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath((discussion_id, post_id)): ValidatedPath<(uuid::Uuid, uuid::Uuid)>,
) -> ApiResult<StatusCode> {
    state.group_discussion_service.delete_post(post_id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List posts in a discussion
pub async fn list_discussion_posts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(discussion_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<GroupDiscussionPost>>>> {
    let posts = state
        .group_discussion_service
        .list_posts(discussion_id.into())
        .await?;
    Ok(Json(ApiResponse::success(posts)))
}

/*----------------------------------------------------------------------
 * Late Penalty Handlers
 *---------------------------------------------------------------------*/

/// List late penalties for a course
pub async fn list_late_penalties(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<LatePenalty>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::AssignmentManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let penalties = state.late_penalty_service.list_penalties(course_id.into()).await?;
    Ok(Json(ApiResponse::success(penalties)))
}

/// Create a late penalty
pub async fn create_late_penalty(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateLatePenaltyCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<LatePenalty>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::AssignmentManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let penalty = state.late_penalty_service.create_penalty(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(penalty))))
}

/// Get a late penalty
pub async fn get_late_penalty(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<LatePenalty>>> {
    let penalty = state
        .late_penalty_service
        .get_penalty(id.into())
        .await?
        .ok_or(ApiError::NotFound("Penalty not found".into()))?;
    Ok(Json(ApiResponse::success(penalty)))
}

/*----------------------------------------------------------------------
 * Discussion Settings Handlers
 *---------------------------------------------------------------------*/

/// List discussion settings for a course
pub async fn list_discussion_settings(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<DiscussionSettings>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let settings = state
        .discussion_settings_service
        .list_settings(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(settings)))
}

/// Create discussion settings
pub async fn create_discussion_settings(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateDiscussionSettingsCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<DiscussionSettings>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let settings = state
        .discussion_settings_service
        .create_settings(cmd)
        .await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(settings))))
}

/// Update discussion settings
pub async fn update_discussion_settings(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateDiscussionSettingsCommand>,
) -> ApiResult<Json<ApiResponse<DiscussionSettings>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::GroupManage,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let settings = state
        .discussion_settings_service
        .update_settings(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(settings)))
}

use uuid::Uuid;
use crate::common::*;
