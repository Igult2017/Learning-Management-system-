//! Discussion Forum Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::discussion::*;
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// List discussion threads
pub async fn list_threads(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ThreadListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DiscussionThread>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let threads = state.discussion_service.list_threads(params).await?;
    Ok(Json(ApiResponse::success(threads)))
}

/// Get discussion thread with details
pub async fn get_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionThreadWithDetails>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.get_thread_with_details(id.into(), Some(auth_user.id.into())).await?
        .ok_or(ApiError::NotFound("Thread not found".into()))?;
    Ok(Json(ApiResponse::success(thread)))
}

/// Create discussion thread
pub async fn create_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateThreadCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<DiscussionThread>>)> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.create_thread(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(thread))))
}

/// Update discussion thread
pub async fn update_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
    ValidatedJson(cmd): ValidatedJson<UpdateThreadCommand>,
) -> ApiResult<Json<ApiResponse<DiscussionThread>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.update_thread(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(thread)))
}

/// Delete discussion thread
pub async fn delete_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.discussion_service.delete_thread(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get course discussion threads
pub async fn get_course_threads(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<EntityId>,
    ValidatedQuery(params): ValidatedQuery<ThreadListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DiscussionThread>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let threads = state.discussion_service.get_course_threads(course_id.into(), params).await?;
    Ok(Json(ApiResponse::success(threads)))
}

/// Pin/unpin thread
pub async fn pin_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionThread>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.pin_thread(id.into()).await?;
    Ok(Json(ApiResponse::success(thread)))
}

pub async fn unpin_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionThread>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.unpin_thread(id.into()).await?;
    Ok(Json(ApiResponse::success(thread)))
}

/// Lock/unlock thread
pub async fn lock_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionThread>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.lock_thread(id.into()).await?;
    Ok(Json(ApiResponse::success(thread)))
}

pub async fn unlock_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionThread>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.unlock_thread(id.into()).await?;
    Ok(Json(ApiResponse::success(thread)))
}

/// Resolve thread
pub async fn resolve_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionThread>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let thread = state.discussion_service.resolve_thread(id.into()).await?;
    Ok(Json(ApiResponse::success(thread)))
}

/// Create post
pub async fn create_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreatePostCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<DiscussionPost>>)> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.discussion_service.create_post(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(post))))
}

/// Get thread posts
pub async fn get_thread_posts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(thread_id): ValidatedPath<EntityId>,
    ValidatedQuery(params): ValidatedQuery<PostListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DiscussionPostWithDetails>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let posts = state.discussion_service.get_thread_posts_with_details(thread_id.into(), Some(auth_user.id.into()), params).await?;
    Ok(Json(ApiResponse::success(posts)))
}

/// Update post
pub async fn update_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
    ValidatedJson(cmd): ValidatedJson<UpdatePostCommand>,
) -> ApiResult<Json<ApiResponse<DiscussionPost>>> {
    // Only author or moderator can update
    let post = state.discussion_service.get_post(id.into()).await?
        .ok_or(ApiError::NotFound("Post not found".into()))?;

    if auth_user.id != post.author_id && !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.discussion_service.update_post(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(post)))
}

/// Delete post
pub async fn delete_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<EntityId>,
) -> ApiResult<StatusCode> {
    let post = state.discussion_service.get_post(id.into()).await?
        .ok_or(ApiError::NotFound("Post not found".into()))?;

    if auth_user.id != post.author_id && !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.discussion_service.delete_post(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Mark as solution
pub async fn mark_solution(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(post_id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<DiscussionPost>>> {
    let thread = state.discussion_service.get_thread(post_id.into()).await?
        .ok_or(ApiError::NotFound("Thread not found".into()))?;

    // Only thread author or moderator can mark solution
    if auth_user.id != thread.author_id && !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.discussion_service.mark_as_solution(post_id.into(), auth_user.id.into()).await?;
    Ok(Json(ApiResponse::success(post)))
}

/// Like/React to post
pub async fn react_to_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateReactionCommand>,
) -> ApiResult<Json<ApiResponse<DiscussionReaction>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let reaction = state.discussion_service.like_post(cmd.post_id, auth_user.id.into(), cmd.reaction_type).await?;
    Ok(Json(ApiResponse::success(reaction)))
}

/// Remove reaction
pub async fn remove_reaction(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(post_id): ValidatedPath<EntityId>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.discussion_service.unlike_post(post_id.into(), auth_user.id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get post reactions
pub async fn get_post_reactions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(post_id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<Vec<DiscussionReaction>>>> {
    let reactions = state.discussion_service.get_post_reactions(post_id.into()).await?;
    Ok(Json(ApiResponse::success(reactions)))
}

/// Search threads
pub async fn search_threads(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ThreadSearchParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DiscussionThread>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let threads = state.discussion_service.search_threads(params).await?;
    Ok(Json(ApiResponse::success(threads)))
}

/// Search posts
pub async fn search_posts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<PostSearchParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DiscussionPost>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let posts = state.discussion_service.search_posts(params).await?;
    Ok(Json(ApiResponse::success(posts)))
}

/// Subscribe to thread
pub async fn subscribe_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(thread_id): ValidatedPath<EntityId>,
) -> ApiResult<StatusCode> {
    state.discussion_service.subscribe_to_thread(thread_id.into(), auth_user.id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Unsubscribe from thread
pub async fn unsubscribe_thread(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(thread_id): ValidatedPath<EntityId>,
) -> ApiResult<StatusCode> {
    state.discussion_service.unsubscribe_from_thread(thread_id.into(), auth_user.id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get thread subscribers
pub async fn get_thread_subscribers(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(thread_id): ValidatedPath<EntityId>,
) -> ApiResult<Json<ApiResponse<Vec<EntityId>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionModerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let subscribers = state.discussion_service.get_thread_subscribers(thread_id.into()).await?;
    Ok(Json(ApiResponse::success(subscribers)))
}

/// Search posts
pub async fn search_posts(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<PostSearchParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<DiscussionPost>>>> {
    if !state.has_permission(&[auth_user.role], Permission::DiscussionRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let posts = state.discussion_service.search_posts(params).await?;
    Ok(Json(ApiResponse::success(posts)))
}