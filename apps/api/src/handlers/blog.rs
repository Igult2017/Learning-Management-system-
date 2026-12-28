//! Blog Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    responses::ApiResponse,
};
use application::services::blog::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use uuid::Uuid;
use crate::common::*;

/// List blog posts
pub async fn list_blog_posts(
    State(state): State<crate::state::AppState>,
    ValidatedQuery(params): ValidatedQuery<BlogListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<BlogPost>>>> {
    let posts = state.blog_service.list_posts(params).await?;
    Ok(Json(ApiResponse::success(posts)))
}

/// Get blog post by ID
pub async fn get_blog_post(
    State(state): State<crate::state::AppState>,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<BlogPost>>> {
    let post = state
        .blog_service
        .get_post(id.into())
        .await?
        .ok_or(ApiError::NotFound("Blog post not found".into()))?;
    Ok(Json(ApiResponse::success(post)))
}

/// Get blog post by slug
pub async fn get_blog_post_by_slug(
    State(state): State<crate::state::AppState>,
    ValidatedPath(slug): ValidatedPath<String>,
) -> ApiResult<Json<ApiResponse<BlogPost>>> {
    let post = state
        .blog_service
        .get_post_by_slug(slug)
        .await?
        .ok_or(ApiError::NotFound("Blog post not found".into()))?;
    Ok(Json(ApiResponse::success(post)))
}

/// Create blog post
pub async fn create_blog_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateBlogPostCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<BlogPost>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::BlogCreate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.blog_service.create_post(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(post))))
}

/// Update blog post
pub async fn update_blog_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateBlogPostCommand>,
) -> ApiResult<Json<ApiResponse<BlogPost>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::BlogUpdate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.blog_service.update_post(id.into(), cmd).await?;
    Ok(Json(ApiResponse::success(post)))
}

/// Delete blog post
pub async fn delete_blog_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::BlogDelete,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.blog_service.delete_post(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish blog post
pub async fn publish_blog_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<BlogPost>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::BlogPublish,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.blog_service.publish_post(id.into()).await?;
    Ok(Json(ApiResponse::success(post)))
}

/// Archive blog post
pub async fn archive_blog_post(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<BlogPost>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::BlogArchive,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let post = state.blog_service.archive_post(id.into()).await?;
    Ok(Json(ApiResponse::success(post)))
}
