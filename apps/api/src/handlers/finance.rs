//! Finance Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::finance::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List fee structures
pub async fn list_fee_structures(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<FeeStructureListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<FeeStructure>>>> {
    if !state.has_permission(&[auth_user.role], Permission::FeeStructureRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let fees = state.finance_service.list_fee_structures(params).await?;
    Ok(Json(ApiResponse::success(fees)))
}

/// Create fee structure
pub async fn create_fee_structure(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateFeeStructureCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<FeeStructure>>)> {
    if !state.has_permission(&[auth_user.role], Permission::FeeStructureCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let fee = state.finance_service.create_fee_structure(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(fee))))
}

/// Get fee structure
pub async fn get_fee_structure(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<FeeStructure>>> {
    let fee = state
        .finance_service
        .get_fee_structure(id.into())
        .await?
        .ok_or(ApiError::NotFound("Fee structure not found".into()))?;
    Ok(Json(ApiResponse::success(fee)))
}

/// Update fee structure
pub async fn update_fee_structure(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateFeeStructureCommand>,
) -> ApiResult<Json<ApiResponse<FeeStructure>>> {
    if !state.has_permission(&[auth_user.role], Permission::FeeStructureUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let fee = state
        .finance_service
        .update_fee_structure(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(fee)))
}

/// Delete fee structure
pub async fn delete_fee_structure(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::FeeStructureDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .finance_service
        .delete_fee_structure(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Generate invoices
pub async fn generate_invoices(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<GenerateInvoicesCommand>,
) -> ApiResult<Json<ApiResponse<Vec<Invoice>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InvoiceGenerate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let invoices = state.finance_service.generate_invoices(cmd).await?;
    Ok(Json(ApiResponse::success(invoices)))
}

/// List invoices
pub async fn list_invoices(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InvoiceListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Invoice>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InvoiceRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let invoices = state.finance_service.list_invoices(params).await?;
    Ok(Json(ApiResponse::success(invoices)))
}

/// Get invoice
pub async fn get_invoice(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Invoice>>> {
    let invoice = state
        .finance_service
        .get_invoice(id.into())
        .await?
        .ok_or(ApiError::NotFound("Invoice not found".into()))?;
    Ok(Json(ApiResponse::success(invoice)))
}

/// Record payment
pub async fn record_payment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<RecordPaymentCommand>,
) -> ApiResult<Json<ApiResponse<Payment>>> {
    if !state.has_permission(&[auth_user.role], Permission::PaymentRecord) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let payment = state.finance_service.record_payment(cmd).await?;
    Ok(Json(ApiResponse::success(payment)))
}

/// List payments
pub async fn list_payments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<PaymentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Payment>>>> {
    if !state.has_permission(&[auth_user.role], Permission::PaymentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let payments = state.finance_service.list_payments(params).await?;
    Ok(Json(ApiResponse::success(payments)))
}

/// Get payment
pub async fn get_payment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Payment>>> {
    let payment = state
        .finance_service
        .get_payment(id.into())
        .await?
        .ok_or(ApiError::NotFound("Payment not found".into()))?;
    Ok(Json(ApiResponse::success(payment)))
}

/// Get student account
pub async fn get_student_account(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<StudentAccount>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let account = state
        .finance_service
        .get_student_account(student_id.into())
        .await?;
    Ok(Json(ApiResponse::success(account)))
}

/// Get student balance
pub async fn get_student_balance(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<domain::value_objects::Money>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::StudentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let balance = state
        .finance_service
        .get_student_balance(student_id.into())
        .await?;
    Ok(Json(ApiResponse::success(balance)))
}

/// Get outstanding invoices
pub async fn get_outstanding_invoices(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<Invoice>>>> {
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::InvoiceRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let invoices = state
        .finance_service
        .get_outstanding_invoices(student_id.into())
        .await?;
    Ok(Json(ApiResponse::success(invoices)))
}

/// Generate receipt
pub async fn generate_receipt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(payment_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Receipt>>> {
    if !state.has_permission(&[auth_user.role], Permission::PaymentRecord) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let receipt = state
        .finance_service
        .generate_receipt(payment_id.into())
        .await?;
    Ok(Json(ApiResponse::success(receipt)))
}

/// Get receipt
pub async fn get_receipt(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Receipt>>> {
    let receipt = state
        .finance_service
        .get_receipt(id.into())
        .await?
        .ok_or(ApiError::NotFound("Receipt not found".into()))?;
    Ok(Json(ApiResponse::success(receipt)))
}

/// Apply fee waiver
pub async fn apply_fee_waiver(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<ApplyFeeWaiverCommand>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::FeeStructureUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.finance_service.apply_fee_waiver(cmd).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Get financial report
pub async fn get_financial_report(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<FinancialReportParams>,
) -> ApiResult<Json<ApiResponse<FinancialReport>>> {
    if !state.has_permission(&[auth_user.role], Permission::FinanceReport) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let report = state.finance_service.get_financial_report(params).await?;
    Ok(Json(ApiResponse::success(report)))
}

/// Export financial data
pub async fn export_financial_data(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<FinancialExportParams>,
) -> ApiResult<Json<ApiResponse<Vec<u8>>>> {
    if !state.has_permission(&[auth_user.role], Permission::FinanceReport) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let data = state.finance_service.export_financial_data(params).await?;
    Ok(Json(ApiResponse::success(data)))
}

/// Process refund
pub async fn process_refund(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<ProcessRefundCommand>,
) -> ApiResult<Json<ApiResponse<Payment>>> {
    if !state.has_permission(&[auth_user.role], Permission::PaymentRefund) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let refund = state.finance_service.process_refund(cmd).await?;
    Ok(Json(ApiResponse::success(refund)))
}
