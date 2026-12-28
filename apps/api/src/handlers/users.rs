//! User Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath},
    responses::ApiResponse,
};
use application::services::auth::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List users
pub async fn list_users(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<UserListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<User>>>> {
    // Check permission
    if !state.has_permission(&[auth_user.role], Permission::UserList) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let users = state.user_repo.list(params).await?;
    Ok(Json(ApiResponse::success(users)))
}

/// Create user
pub async fn create_user(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateUserCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<User>>)> {
    // Check permission
    if !state.has_permission(&[auth_user.role], Permission::UserCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let user = state.user_repo.create(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(user))))
}

/// Get user by ID
pub async fn get_user(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<User>>> {
    // Check permission - users can view their own profile, admins can view all
    if auth_user.id != id.into() && !state.has_permission(&[auth_user.role], Permission::UserRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let user = state
        .user_repo
        .get_by_id(id.into())
        .await?
        .ok_or(ApiError::NotFound("User not found".into()))?;
    Ok(Json(ApiResponse::success(user)))
}

/// Update user
pub async fn update_user(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateUserCommand>,
) -> ApiResult<Json<ApiResponse<User>>> {
    // Check permission
    if auth_user.id != id.into() && !state.has_permission(&[auth_user.role], Permission::UserUpdate)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let user = state
        .user_repo
        .get_by_id(id.into())
        .await?
        .ok_or(ApiError::NotFound("User not found".into()))?;

    // Update fields
    if let Some(email) = cmd.email {
        user.email = Email::new(email)?;
    }
    if let Some(first_name) = cmd.first_name {
        user.first_name = first_name;
    }
    if let Some(last_name) = cmd.last_name {
        user.last_name = last_name;
    }
    if let Some(phone) = cmd.phone {
        user.phone = Some(PhoneNumber::new(phone)?);
    }
    if let Some(profile_image) = cmd.profile_image {
        user.profile_image = Some(profile_image);
    }
    if let Some(role) = cmd.role {
        // Only admins can change roles
        if !state.has_permission(&[auth_user.role], Permission::UserUpdate) {
            return Err(ApiError::Forbidden("Cannot change role".into()));
        }
        user.role = role;
    }
    if let Some(status) = cmd.status {
        user.status = status;
    }

    state.user_repo.update(&user).await?;
    Ok(Json(ApiResponse::success(user)))
}

/// Delete user
pub async fn delete_user(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    // Only admins can delete users
    if !state.has_permission(&[auth_user.role], Permission::UserDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.user_repo.delete(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Assign role to user
pub async fn assign_role(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AssignRoleCommand>,
) -> ApiResult<Json<ApiResponse<User>>> {
    if !state.has_permission(&[auth_user.role], Permission::RoleManagement) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let mut user = state
        .user_repo
        .get_by_id(id.into())
        .await?
        .ok_or(ApiError::NotFound("User not found".into()))?;

    user.role = cmd.role;
    state.user_repo.update(&user).await?;

    // Log audit
    state
        .audit_log(
            Some(auth_user.id),
            "role_assigned",
            "user",
            Some(user.id),
            None,
            Some(serde_json::json!({"role": cmd.role.to_string()})),
        )
        .await?;

    Ok(Json(ApiResponse::success(user)))
}

/// Revoke role from user
pub async fn revoke_role(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(role): ValidatedPath<domain::enums::UserRole>,
) -> ApiResult<Json<ApiResponse<User>>> {
    if !state.has_permission(&[auth_user.role], Permission::RoleManagement) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let mut user = state
        .user_repo
        .get_by_id(id.into())
        .await?
        .ok_or(ApiError::NotFound("User not found".into()))?;

    // Prevent removing last admin
    if role == UserRole::SystemAdmin {
        let admin_count = state
            .user_repo
            .get_by_role(UserRole::SystemAdmin)
            .await?
            .len();
        if admin_count <= 1 && user.role == UserRole::SystemAdmin {
            return Err(ApiError::Forbidden(
                "Cannot remove last system admin".into(),
            ));
        }
    }

    if user.role == role {
        user.role = UserRole::Student; // Default fallback
    }

    state.user_repo.update(&user).await?;

    state
        .audit_log(
            Some(auth_user.id),
            "role_revoked",
            "user",
            Some(user.id),
            None,
            Some(serde_json::json!({"revoked_role": role.to_string()})),
        )
        .await?;

    Ok(Json(ApiResponse::success(user)))
}
