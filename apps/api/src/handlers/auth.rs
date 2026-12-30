//! Authentication Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::auth::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub role: String,
}

/// Register a new user
pub async fn register(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<RegisterCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<AuthResponse>>)> {
    let response = state.auth_service.register(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(response))))
}

/// Login user
pub async fn login(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<LoginCommand>,
) -> ApiResult<Json<ApiResponse<AuthResponse>>> {
    let response = state.auth_service.login(cmd).await?;
    Ok(Json(ApiResponse::success(response)))
}

/// Logout user
pub async fn logout(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<StatusCode> {
    state.auth_service.logout(auth_user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Refresh access token
pub async fn refresh_token(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<RefreshTokenCommand>,
) -> ApiResult<Json<ApiResponse<AuthResponse>>> {
    let response = state.auth_service.refresh_token(cmd.refresh_token).await?;
    Ok(Json(ApiResponse::success(response)))
}

/// Forgot password
pub async fn forgot_password(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<ForgotPasswordCommand>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state.auth_service.forgot_password(cmd).await?;
    Ok(Json(ApiResponse::success(())))
}

/// Reset password
pub async fn reset_password(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<ResetPasswordCommand>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state.auth_service.reset_password(cmd).await?;
    Ok(Json(ApiResponse::success(())))
}

/// Verify email
pub async fn verify_email(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<VerifyEmailCommand>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state.auth_service.verify_email(cmd.token).await?;
    Ok(Json(ApiResponse::success(())))
}

/// Change password
pub async fn change_password(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<ChangePasswordCommand>,
) -> ApiResult<Json<ApiResponse<()>>> {
    state
        .auth_service
        .change_password(auth_user.id, cmd)
        .await?;
    Ok(Json(ApiResponse::success(())))
}

/// Update user profile
pub async fn update_profile(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<UpdateUserCommand>,
) -> ApiResult<Json<ApiResponse<UserResponse>>> {
    let user = state.auth_service.update_user(auth_user.id, cmd).await?;
    Ok(Json(ApiResponse::success(UserResponse {
        id: user.id.to_string(),
        email: user.email.to_string(),
        first_name: user.first_name,
        last_name: user.last_name,
        role: user.role,
        status: user.status,
        email_verified: user.email_verified,
    })))
}

/// Get current user
pub async fn get_current_user(auth_user: AuthUser) -> ApiResult<Json<ApiResponse<UserResponse>>> {
    Ok(Json(ApiResponse::success(UserResponse {
        id: auth_user.id.to_string(),
        email: auth_user.email,
        first_name: String::new(), // Would fetch from user repo
        last_name: String::new(),
        role: auth_user.role,
        status: domain::enums::UserStatus::Active,
        email_verified: true,
    })))
}
