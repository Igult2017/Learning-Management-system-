//! Instructor Blog Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::common::{Pagination as CommonPagination, PaginatedResult};
use application::services::instructor_blog::{InstructorBlogService, InstructorBlogCreate, InstructorBlogUpdate, InstructorBlogListParams, InstructorBlogPost as ServiceInstructorBlogPost};
use axum::{extract::State, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::common::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct InstructorBlogPost {
    pub id: String,
    pub author_id: String,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
    pub status: String,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ServiceInstructorBlogPost> for InstructorBlogPost {
    fn from(post: ServiceInstructorBlogPost) -> Self {
        Self {
            id: post.id.to_string(),
            author_id: post.author_id.to_string(),
            title: post.title,
            slug: post.slug,
            content: post.content,
            excerpt: post.excerpt,
            featured_image: post.featured_image,
            status: post.status,
            published_at: post.published_at,
            created_at: post.created_at,
            updated_at: post.updated_at,
        }
    }
}

/// List instructor's blog posts
pub async fn list_blogs(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorBlogListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorBlogPost>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    let instructor_blog_params = InstructorBlogListParams {
        page: Some(pagination.page),
        per_page: Some(pagination.per_page),
        status: params.status,
    };

    let result = state.instructor_blog_service
        .list_blogs(auth_user.id, instructor_blog_params)
        .await?;

    let mapped = PaginatedResult {
        data: result.data.into_iter().map(Into::into).collect(),
        total: result.total,
        pagination: result.pagination,
    };

    Ok(Json(ApiResponse::success(mapped)))
}

/// Create instructor blog post
pub async fn create_blog(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<InstructorBlogCreate>,
) -> ApiResult<(StatusCode, Json<ApiResponse<InstructorBlogPost>>)> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let service_cmd = application::services::instructor_blog::InstructorBlogCreate {
        title: cmd.title,
        slug: cmd.slug,
        content: cmd.content,
        excerpt: cmd.excerpt,
        featured_image: cmd.featured_image,
        status: cmd.status,
    };

    let blog = state.instructor_blog_service
        .create_blog(auth_user.id, service_cmd)
        .await?
        .into();

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(blog)),
    ))
}

/// Update instructor blog post
pub async fn update_blog(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(blog_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<InstructorBlogUpdate>,
) -> ApiResult<Json<ApiResponse<InstructorBlogPost>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let service_cmd = application::services::instructor_blog::InstructorBlogUpdate {
        title: cmd.title,
        slug: cmd.slug,
        content: cmd.content,
        excerpt: cmd.excerpt,
        featured_image: cmd.featured_image,
        status: cmd.status,
    };

    let blog = state.instructor_blog_service
        .update_blog(blog_id.into(), service_cmd)
        .await?
        .into();

    Ok(Json(ApiResponse::success(blog)))
}

/// Delete instructor blog post
pub async fn delete_blog(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(blog_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.instructor_blog_service
        .delete_blog(blog_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Publish instructor blog post
pub async fn publish_blog(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(blog_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<InstructorBlogPost>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let blog = state.instructor_blog_service
        .publish_blog(blog_id.into())
        .await?
        .into();

    Ok(Json(ApiResponse::success(blog)))
}

/// Archive instructor blog post
pub async fn archive_blog(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(blog_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<InstructorBlogPost>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let blog = state.instructor_blog_service
        .archive_blog(blog_id.into())
        .await?
        .into();

    Ok(Json(ApiResponse::success(blog)))
}
        content: "Content".to_string(),
        excerpt: None,
        featured_image: None,
        status: "Archived".to_string(),
        published_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };

    Ok(Json(ApiResponse::success(blog)))
}