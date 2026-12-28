//! Certificate Handlers
//!
//! Provides HTTP endpoints for certificate management:
//! - List certificates
//! - Create certificates
//! - Get certificate by ID
//! - Revoke certificate
//! - Reinstate certificate
//! - List certificates by student
//! - List certificates by course
//! - Get certificate by number
//! - Expire expired certificates

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    responses::ApiResponse,
};
use application::services::certificate::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use uuid::Uuid;
use crate::common::*;

/// List all certificates
pub async fn list_certificates(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<Vec<Certificate>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateRead,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let certs = state.certificate_service.list().await?;
    Ok(Json(ApiResponse::success(certs)))
}

/// Create a new certificate
pub async fn create_certificate(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateCertificateCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Certificate>>)> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateGenerate,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let cert = state.certificate_service.create_certificate(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(cert))))
}

/// Get certificate by ID
pub async fn get_certificate(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Certificate>>> {
    let cert = state.certificate_service.get_certificate(id.into()).await?;
    Ok(Json(ApiResponse::success(cert)))
}

/// Revoke a certificate
pub async fn revoke_certificate(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Certificate>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateRevoke,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let cert = state.certificate_service.revoke_certificate(id.into()).await?;
    Ok(Json(ApiResponse::success(cert)))
}

/// Reinstate a revoked certificate
pub async fn reinstate_certificate(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Certificate>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateRevoke,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let cert = state
        .certificate_service
        .reinstate_certificate(id.into())
        .await?;
    Ok(Json(ApiResponse::success(cert)))
}

/// List certificates by student
pub async fn list_student_certificates(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Certificate>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateRead,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let certs = state
        .certificate_service
        .get_by_student(student_id.into())
        .await?;
    Ok(Json(ApiResponse::success(certs)))
}

/// List certificates by course
pub async fn list_course_certificates(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Certificate>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateRead,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let certs = state
        .certificate_service
        .get_by_course(course_id.into())
        .await?;
    Ok(Json(ApiResponse::success(certs)))
}

/// Get certificate by certificate number
pub async fn get_certificate_by_number(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(number): ValidatedPath<String>,
) -> ApiResult<Json<ApiResponse<Certificate>>> {
    let cert = state
        .certificate_service
        .get_by_number(&number)
        .await?;
    Ok(Json(ApiResponse::success(cert)))
}

/// Expire expired certificates
pub async fn expire_expired_certificates(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
) -> ApiResult<Json<ApiResponse<Vec<Certificate>>>> {
    if !state.has_permission(
        &[auth_user.role],
        application::services::auth::Permission::CertificateRevoke,
    ) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let expired = state.certificate_service.check_expiry().await?;
    Ok(Json(ApiResponse::success(expired)))
}
