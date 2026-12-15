//! Finance and Payment Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};

/// Finance Service
#[async_trait]
pub trait FinanceService: Send + Sync {
    async fn create_fee_structure(&self, cmd: CreateFeeStructureCommand) -> DomainResult<FeeStructure>;
    async fn get_fee_structure(&self, id: EntityId) -> DomainResult<FeeStructure>;
    async fn update_fee_structure(&self, id: EntityId, cmd: UpdateFeeStructureCommand) -> DomainResult<FeeStructure>;
    async fn delete_fee_structure(&self, id: EntityId) -> DomainResult<()>;
    async fn list_fee_structures(&self, params: FeeStructureListParams) -> DomainResult<PaginatedResult<FeeStructure>>;
    async fn generate_invoices(&self, cmd: GenerateInvoicesCommand) -> DomainResult<Vec<Invoice>>;
    async fn get_invoice(&self, id: EntityId) -> DomainResult<Invoice>;
    async fn list_invoices(&self, params: InvoiceListParams) -> DomainResult<PaginatedResult<Invoice>>;
    async fn record_payment(&self, cmd: RecordPaymentCommand) -> DomainResult<Payment>;
    async fn get_payment(&self, id: EntityId) -> DomainResult<Payment>;
    async fn list_payments(&self, params: PaymentListParams) -> DomainResult<PaginatedResult<Payment>>;
    async fn get_student_account(&self, student_id: EntityId) -> DomainResult<StudentAccount>;
    async fn get_student_balance(&self, student_id: EntityId) -> DomainResult<Money>;
    async fn get_outstanding_invoices(&self, student_id: EntityId) -> DomainResult<Vec<Invoice>>;
    async fn generate_receipt(&self, payment_id: EntityId) -> DomainResult<Receipt>;
    async fn get_receipt(&self, id: EntityId) -> DomainResult<Receipt>;
    async fn apply_fee_waiver(&self, cmd: ApplyFeeWaiverCommand) -> DomainResult<()>;
    async fn get_financial_report(&self, params: FinancialReportParams) -> DomainResult<FinancialReport>;
    async fn export_financial_data(&self, params: FinancialExportParams) -> DomainResult<Vec<u8>>;
    async fn process_refund(&self, cmd: ProcessRefundCommand) -> DomainResult<Payment>;

/// Fee Structure Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateFeeStructureCommand {
    pub program_id: EntityId,
    pub academic_year_id: EntityId,
    pub fee_type: FeeType,
    pub amount: Money,
    pub due_date: NaiveDate,
    pub is_mandatory: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateFeeStructureCommand {
    pub amount: Option<Money>,
    pub due_date: Option<NaiveDate>,
    pub is_mandatory: Option<bool>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeStructureListParams {
    pub pagination: Pagination,
    pub filters: FeeStructureFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FeeStructureFilters {
    pub program_id: Option<EntityId>,
    pub academic_year_id: Option<EntityId>,
    pub fee_type: Option<FeeType>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GenerateInvoicesCommand {
    pub program_id: EntityId,
    pub academic_year_id: EntityId,
    pub fee_structure_ids: Vec<EntityId>,
    pub student_ids: Option<Vec<EntityId>>,
    pub due_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InvoiceListParams {
    pub pagination: Pagination,
    pub filters: InvoiceFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InvoiceFilters {
    pub student_id: Option<EntityId>,
    pub status: Option<PaymentStatus>,
    pub fee_type: Option<FeeType>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordPaymentCommand {
    pub invoice_id: EntityId,
    pub student_id: EntityId,
    pub amount: Money,
    pub payment_method: PaymentMethod,
    pub transaction_id: Option<String>,
    pub paid_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentListParams {
    pub pagination: Pagination,
    pub filters: PaymentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PaymentFilters {
    pub student_id: Option<EntityId>,
    pub invoice_id: Option<EntityId>,
    pub status: Option<PaymentStatus>,
    pub payment_method: Option<PaymentMethod>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ApplyFeeWaiverCommand {
    pub student_id: EntityId,
    pub fee_type: FeeType,
    pub amount: Money,
    pub reason: String,
    pub approved_by: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FinancialReportParams {
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub format: ExportFormat,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FinancialExportParams {
    pub from_date: NaiveDate,
    pub to_date: NaiveDate,
    pub export_type: FinancialExportType,
    pub format: ExportFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FinancialExportType {
    Invoices,
    Payments,
    OutstandingBalances,
    RevenueByProgram,
    RevenueByFeeType,
    StudentBalances,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProcessRefundCommand {
    pub payment_id: EntityId,
    pub amount: Money,
    pub reason: String,
    pub processed_by: EntityId,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentAccount {
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub balance: Money,
    pub total_charged: Money,
    pub total_paid: Money,
    pub outstanding_amount: Money,
    pub last_payment_date: Option<DateTime<Utc>>,
    pub account_status: AccountStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AccountStatus {
    Current,
    Overdue,
    Delinquent,
    Suspended,
    Clear,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FinancialReport {
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub total_revenue: Money,
    pub total_invoiced: Money,
    pub total_collected: Money,
    pub total_outstanding: Money,
    pub collection_rate: f32,
    pub revenue_by_program: Vec<ProgramRevenue>,
    pub revenue_by_fee_type: Vec<FeeTypeRevenue>,
    pub outstanding_by_program: Vec<ProgramOutstanding>,
    pub payment_method_breakdown: Vec<PaymentMethodBreakdown>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProgramRevenue {
    pub program_id: EntityId,
    pub program_name: String,
    pub total_invoiced: Money,
    pub total_collected: Money,
    pub collection_rate: f32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FeeTypeRevenue {
    pub fee_type: FeeType,
    pub total_invoiced: Money,
    pub total_collected: Money,
    pub collection_rate: f32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProgramOutstanding {
    pub program_id: EntityId,
    pub program_name: String,
    pub student_count: u32,
    pub total_outstanding: Money,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaymentMethodBreakdown {
    pub method: PaymentMethod,
    pub count: u32,
    pub total_amount: Money,
    pub percentage: f32,
}