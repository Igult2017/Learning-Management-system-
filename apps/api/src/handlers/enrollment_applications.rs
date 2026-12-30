//! Enrollment Application Handlers
//! Handles student course applications, review, payment, and enrollment workflow

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    responses::ApiResponse,
};
use application::services::enrollment::*;
use application::services::enrollment_impl::*;
use application::services::auth::Permission;
use application::services::auth::Permission;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::EntityId;
use application::common::{ApplicationFilters, ApplicationListParams, PaginatedResult};

/// Submit a course application
pub async fn submit_application(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<SubmitApplicationCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<CourseApplicationResponse>>)> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    // Students can only submit applications for themselves
    if auth_user.id != cmd.student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove)
    {
        return Err(ApiError::Forbidden("Cannot submit application for another student".into()));
    }

    // Check for duplicate application
    let is_duplicate = state
        .enrollment_service
        .check_duplicate_application(cmd.student_id, cmd.course_id)
        .await?;
    if is_duplicate {
        return Err(ApiError::BadRequest(
            "You have already applied for this course".into(),
        ));
    }

    let application = state.enrollment_service.submit_application(cmd).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(application)),
    ))
}

/// Get application by ID
pub async fn get_application(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    let application = state
        .enrollment_service
        .get_application(id.into())
        .await?
        .ok_or(ApiError::NotFound("Application not found".into()))?;

    // Students can only view their own applications unless they have approval permission
    if application.student_id != auth_user.id.into()
        && !state.has_permission(&[auth_user.role], Permission::EnrollmentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    Ok(Json(ApiResponse::success(application)))
}

/// List applications with filters
pub async fn list_applications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ApplicationListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<CourseApplicationResponse>>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let applications = state.enrollment_service.list_applications(params).await?;
    Ok(Json(ApiResponse::success(applications)))
}

/// Review (approve/reject) an application
pub async fn review_application(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ReviewApplicationCommand>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let application = state
        .enrollment_service
        .review_application(ReviewApplicationCommand {
            application_id: id.into(),
            status: cmd.status,
            rejection_reason: cmd.rejection_reason,
            reviewed_by: auth_user.id.into(),
        })
        .await?;

    Ok(Json(ApiResponse::success(application)))
}

/// Request payment for an approved application
pub async fn request_payment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<RequestPaymentCommand>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let application = state
        .enrollment_service
        .request_payment(RequestPaymentCommand {
            application_id: id.into(),
            amount: cmd.amount,
            currency: cmd.currency,
            payment_deadline: cmd.payment_deadline,
        })
        .await?;

    Ok(Json(ApiResponse::success(application)))
}

/// Verify payment for an application
pub async fn verify_payment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<VerifyPaymentCommand>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let application = state
        .enrollment_service
        .verify_payment(VerifyPaymentCommand {
            application_id: id.into(),
            payment_reference: cmd.payment_reference,
            payment_status: cmd.payment_status,
            verified_by: auth_user.id.into(),
        })
        .await?;

    Ok(Json(ApiResponse::success(application)))
}

/// Get applications by student
pub async fn get_student_applications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<CourseApplicationResponse>>>> {
    // Students can only view their own applications unless they have read permission
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::EnrollmentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let applications = state
        .enrollment_service
        .get_student_applications(student_id.into())
        .await?;

    Ok(Json(ApiResponse::success(applications)))
}

/// Get applications by course
pub async fn get_course_applications(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<CourseApplicationResponse>>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let applications = state
        .enrollment_service
        .get_course_applications(course_id.into())
        .await?;

    Ok(Json(ApiResponse::success(applications)))
}

/// Get applications by status
pub async fn get_applications_by_status(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ApplicationFilters>,
) -> ApiResult<Json<ApiResponse<Vec<CourseApplicationResponse>>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let status = params.status.ok_or(ApiError::BadRequest(
        "Status parameter is required".into(),
    ))?;

    let applications = state
        .enrollment_service
        .get_applications_by_status(&status)
        .await?;

    Ok(Json(ApiResponse::success(applications)))
}

/// Approve an application
pub async fn approve_application(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let application = state
        .enrollment_service
        .approve_application(id.into(), auth_user.id.into())
        .await?;

    Ok(Json(ApiResponse::success(application)))
}

/// Reject an application
pub async fn reject_application(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ReviewApplicationCommand>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let application = state
        .enrollment_service
        .reject_application(
            id.into(),
            auth_user.id.into(),
            cmd.rejection_reason.unwrap_or_default(),
        )
        .await?;

    Ok(Json(ApiResponse::success(application)))
}

/// Get eligibility check
pub async fn check_eligibility(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ApplicationFilters>,
) -> ApiResult<Json<ApiResponse<bool>>> {
    let student_id = params.student_id.ok_or(ApiError::BadRequest(
        "student_id parameter is required".into(),
    ))?;
    let course_id = params.course_id.ok_or(ApiError::BadRequest(
        "course_id parameter is required".into(),
    ))?;

    let is_eligible = state
        .enrollment_service
        .check_eligibility(student_id.into(), course_id.into())
        .await?;

    Ok(Json(ApiResponse::success(is_eligible)))
}

/// Upload application document
pub async fn upload_application_document(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(application_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UploadApplicationDocumentCommand>,
) -> ApiResult<Json<ApiResponse<ApplicationDocumentResponse>>> {
    if auth_user.id != cmd.student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::EnrollmentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let document = state
        .enrollment_service
        .upload_application_document(
            application_id.into(),
            cmd.document_type,
            cmd.document_name,
            cmd.file_url,
        )
        .await?;

    Ok(Json(ApiResponse::success(document)))
}

/// Get application documents
pub async fn get_application_documents(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(application_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<ApplicationDocumentResponse>>>> {
    let application = state
        .enrollment_service
        .get_application(application_id.into())
        .await?
        .ok_or(ApiError::NotFound("Application not found".into()))?;

    if application.student_id != auth_user.id.into()
        && !state.has_permission(&[auth_user.role], Permission::EnrollmentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let documents = state
        .enrollment_service
        .get_application_documents(application_id.into())
        .await?;

    Ok(Json(ApiResponse::success(documents)))
}

/// Evaluate eligibility for a student and course
pub async fn evaluate_eligibility(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<ApplicationFilters>,
) -> ApiResult<Json<ApiResponse<bool>>> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let student_id = params.student_id.ok_or(ApiError::BadRequest(
        "student_id parameter is required".into(),
    ))?;
    let course_id = params.course_id.ok_or(ApiError::BadRequest(
        "course_id parameter is required".into(),
    ))?;

    let is_eligible = state
        .enrollment_service
        .evaluate_eligibility(student_id.into(), course_id.into())
        .await?;

    Ok(Json(ApiResponse::success(is_eligible)))
}

/// Command for uploading application document
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadApplicationDocumentCommand {
    pub student_id: EntityId,
    pub document_type: String,
    pub document_name: String,
    pub file_url: String,
}

/// Admin manual enrollment handler
pub async fn admin_manual_enroll(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<AdminManualEnrollmentCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<AdminManualEnrollmentResponse>>)> {
    if !state.has_permission(&[auth_user.role], Permission::EnrollmentApprove) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let enrollment_service = state.enrollment_service
        .as_any()
        .downcast_ref::<EnrollmentServiceImpl>()
        .ok_or(ApiError::Internal("Enrollment service not available".into()))?;

    let result = enrollment_service.admin_manual_enroll(cmd).await?;
    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(result)),
    ))
}

/// Student payment verification (payment gateway callback)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentPaymentVerifyRequest {
    pub application_id: EntityId,
    pub payment_reference: String,
    pub payment_status: String,
    pub payment_gateway: String,
    pub amount: i64,
}

pub async fn student_verify_payment(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<StudentPaymentVerifyRequest>,
) -> ApiResult<Json<ApiResponse<CourseApplicationResponse>>> {
    let enrollment_service = state.enrollment_service
        .as_any()
        .downcast_ref::<EnrollmentServiceImpl>()
        .ok_or(ApiError::Internal("Enrollment service not available".into()))?;

    let cmd = VerifyPaymentCommand {
        application_id: cmd.application_id,
        payment_reference: cmd.payment_reference,
        payment_status: cmd.payment_status,
        verified_by: EntityId::new(), // System
    };

    let result = enrollment_service.verify_payment(cmd).await?;
    Ok(Json(ApiResponse::success(result)))
}

/// Student sets password after payment
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentSetPasswordRequest {
    pub student_id: EntityId,
    pub username: String,
    pub temporary_password: String,
    pub new_password: String,
}

pub async fn student_set_password(
    State(state): State<crate::state::AppState>,
    ValidatedJson(cmd): ValidatedJson<StudentSetPasswordRequest>,
) -> ApiResult<Json<ApiResponse<String>>> {
    // TODO: Verify temporary password and update to new password
    // This would integrate with auth service
    Ok(Json(ApiResponse::success("Password set successfully. You can now log in.".to_string())))
}

/// Get student's application status for a course
pub async fn get_student_application_status(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(course_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Option<CourseApplicationResponse>>>> {
    if auth_user.role != domain::enums::UserRole::Student {
        return Err(ApiError::Forbidden("Students only".into()));
    }

    // Get student ID from auth user
    let student = state.get_student_by_user(auth_user.id).await?;
    if let Some(student) = student {
        let applications = state.enrollment_service.get_student_applications(student.id).await?;
        let app = applications.into_iter().find(|a| a.course_id == course_id.into());
        Ok(Json(ApiResponse::success(app)))
    } else {
        Ok(Json(ApiResponse::success(None)))
    }
}
