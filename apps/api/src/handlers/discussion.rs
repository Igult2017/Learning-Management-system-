use crate::state::AppState;
use api_common::{errors::{ApiError, ApiResult}, responses::ApiResponse};
use application::services::discussion::*;
use axum::{
    extract::{Path, Query, State},
    response::Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::common::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct ListThreadsQuery {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub course_id: Option<Uuid>,
    pub status: Option<String>,
    pub author_id: Option<Uuid>,
}

pub async fn list_threads(
    State(state): State<AppState>,
    Query(query): Query<ListThreadsQuery>,
) -> ApiResult<Json<ApiResponse<PaginatedResponse<ThreadResponse>>>> {
    let params = ThreadListParams {
        pagination: Pagination::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20))?,
        filters: ThreadFilters {
            course_id: query.course_id.map(EntityId::from),
            status: query.status.and_then(|s| s.parse().ok()),
            author_id: query.author_id.map(EntityId::from),
            is_pinned: None,
            is_locked: None,
            from_date: None,
            to_date: None,
        },
        sort: None,
    };

    let result = state.discussion_service.list_threads(params).await?;
    Ok(Json(ApiResponse::success(result.into())))
}

#[derive(Deserialize)]
pub struct CreateThreadBody {
    pub course_id: Uuid,
    pub title: String,
    pub content: String,
    pub is_anonymous_allowed: Option<bool>,
}

pub async fn create_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Json(body): Json<CreateThreadBody>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let cmd = CreateThreadCommand {
        course_id: EntityId::from(body.course_id),
        author_id: auth_user.id,
        title: body.title,
        content: body.content,
        is_anonymous_allowed: body.is_anonymous_allowed.unwrap_or(false),
    };

    let thread = state.discussion_service.create_thread(cmd).await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn get_thread(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let thread = state
        .discussion_service
        .get_thread(EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

#[derive(Deserialize)]
pub struct UpdateThreadBody {
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_pinned: Option<bool>,
    pub is_anonymous_allowed: Option<bool>,
}

pub async fn update_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateThreadBody>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let cmd = UpdateThreadCommand {
        title: body.title,
        content: body.content,
        is_pinned: body.is_pinned,
        is_anonymous_allowed: body.is_anonymous_allowed,
    };

    let thread = state
        .discussion_service
        .update_thread(auth_user.id, EntityId::from(id), cmd)
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn delete_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state
        .discussion_service
        .delete_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(())))
}

pub async fn pin_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let thread = state
        .discussion_service
        .pin_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn unpin_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let thread = state
        .discussion_service
        .unpin_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn lock_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let thread = state
        .discussion_service
        .lock_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn unlock_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let thread = state
        .discussion_service
        .unlock_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn resolve_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<ThreadResponse>>> {
    let thread = state
        .discussion_service
        .resolve_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(thread.into())))
}

pub async fn get_course_threads(
    State(state): State<AppState>,
    Path(course_id): Path<Uuid>,
    Query(query): Query<ListThreadsQuery>,
) -> ApiResult<Json<ApiResponse<PaginatedResponse<ThreadResponse>>>> {
    let params = ThreadListParams {
        pagination: Pagination::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20))?,
        filters: ThreadFilters {
            course_id: Some(EntityId::from(course_id)),
            status: query.status.and_then(|s| s.parse().ok()),
            author_id: query.author_id.map(EntityId::from),
            is_pinned: None,
            is_locked: None,
            from_date: None,
            to_date: None,
        },
        sort: None,
    };

    let result = state.discussion_service.list_threads(params).await?;
    Ok(Json(ApiResponse::success(result.into())))
}

#[derive(Deserialize)]
pub struct GetThreadPostsQuery {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

pub async fn get_thread_posts(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(query): Query<GetThreadPostsQuery>,
) -> ApiResult<Json<ApiResponse<PaginatedResponse<PostResponse>>>> {
    let params = PostListParams {
        pagination: Pagination::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20))?,
        filters: PostFilters {
            thread_id: Some(EntityId::from(id)),
            author_id: None,
            is_solution: None,
            from_date: None,
            to_date: None,
        },
        sort: None,
    };

    let result = state.discussion_service.get_thread_posts(params).await?;
    Ok(Json(ApiResponse::success(result.into())))
}

#[derive(Deserialize)]
pub struct CreatePostBody {
    pub content: String,
    pub parent_id: Option<Uuid>,
}

pub async fn create_post(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(thread_id): Path<Uuid>,
    Json(body): Json<CreatePostBody>,
) -> ApiResult<Json<ApiResponse<PostResponse>>> {
    let cmd = CreatePostCommand {
        thread_id: EntityId::from(thread_id),
        author_id: auth_user.id,
        content: body.content,
        parent_id: body.parent_id.map(EntityId::from),
    };

    let post = state.discussion_service.create_post(cmd).await?;
    Ok(Json(ApiResponse::success(post.into())))
}

#[derive(Deserialize)]
pub struct UpdatePostBody {
    pub content: Option<String>,
}

pub async fn update_post(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePostBody>,
) -> ApiResult<Json<ApiResponse<PostResponse>>> {
    let cmd = UpdatePostCommand {
        content: body.content,
    };

    let post = state
        .discussion_service
        .update_post(auth_user.id, EntityId::from(id), cmd)
        .await?;
    Ok(Json(ApiResponse::success(post.into())))
}

pub async fn delete_post(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state
        .discussion_service
        .delete_post(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(())))
}

pub async fn mark_solution(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<PostResponse>>> {
    let post = state
        .discussion_service
        .mark_solution(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(post.into())))
}

#[derive(Deserialize)]
pub struct ReactBody {
    pub reaction_type: String,
}

pub async fn react_to_post(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<ReactBody>,
) -> ApiResult<Json<ApiResponse<PostResponse>>> {
    let reaction_type = body
        .reaction_type
        .parse()
        .map_err(|_| ApiError::BadRequest("Invalid reaction type".into()))?;
    let post = state
        .discussion_service
        .react_to_post(auth_user.id, EntityId::from(id), reaction_type)
        .await?;
    Ok(Json(ApiResponse::success(post.into())))
}

pub async fn remove_reaction(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<PostResponse>>> {
    let post = state
        .discussion_service
        .remove_reaction(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(post.into())))
}

pub async fn get_post_reactions(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<ReactionResponse>>>> {
    let reactions = state
        .discussion_service
        .get_post_reactions(EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(
        reactions.into_iter().map(|r| r.into()).collect(),
    )))
}

#[derive(Deserialize)]
pub struct SearchThreadsQuery {
    pub q: String,
    pub course_id: Option<Uuid>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

pub async fn search_threads(
    State(state): State<AppState>,
    Query(query): Query<SearchThreadsQuery>,
) -> ApiResult<Json<ApiResponse<PaginatedResponse<ThreadResponse>>>> {
    let params = ThreadSearchParams {
        pagination: Pagination::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20))?,
        query: query.q,
        course_id: query.course_id.map(EntityId::from),
        author_id: None,
        status: None,
        from_date: None,
        to_date: None,
    };

    let result = state.discussion_service.search_threads(params).await?;
    Ok(Json(ApiResponse::success(result.into())))
}

#[derive(Deserialize)]
pub struct SearchPostsQuery {
    pub q: String,
    pub thread_id: Option<Uuid>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

pub async fn search_posts(
    State(state): State<AppState>,
    Query(query): Query<SearchPostsQuery>,
) -> ApiResult<Json<ApiResponse<PaginatedResponse<PostResponse>>>> {
    let params = PostSearchParams {
        pagination: Pagination::new(query.page.unwrap_or(1), query.per_page.unwrap_or(20))?,
        query: query.q,
        thread_id: query.thread_id.map(EntityId::from),
        author_id: None,
        from_date: None,
        to_date: None,
    };

    let result = state.discussion_service.search_posts(params).await?;
    Ok(Json(ApiResponse::success(result.into())))
}

pub async fn subscribe_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state
        .discussion_service
        .subscribe_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(())))
}

pub async fn unsubscribe_thread(
    State(state): State<AppState>,
    auth_user: crate::AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state
        .discussion_service
        .unsubscribe_thread(auth_user.id, EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(())))
}

pub async fn get_thread_subscribers(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<UserResponse>>>> {
    let subscribers = state
        .discussion_service
        .get_thread_subscribers(EntityId::from(id))
        .await?;
    Ok(Json(ApiResponse::success(
        subscribers.into_iter().map(|u| u.into()).collect(),
    )))
}
