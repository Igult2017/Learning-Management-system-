//! Finance and Payment Services

use crate::common::{
    AccountFilters, AccountListParams, AccountStatus, EntityId, ExportFormat, FeeStructure,
    FeeStructureFilters, FeeStructureListParams, FeeType, Invoice, InvoiceFilters,
    InvoiceListParams, Money, PaginatedResult, Pagination, Payment, PaymentFilters,
    PaymentListParams, PaymentMethod, PaymentStatus, Percentage, Receipt, ReceiptFilters,
    ReceiptListParams, Sort, StudentAccount,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use domain::errors::{DomainError, DomainResult};

/// Finance Service
#[async_trait]
pub trait FinanceService: Send + Sync {
    async fn create_fee_structure(
        &self,
        cmd: CreateFeeStructureCommand,
    ) -> DomainResult<FeeStructure>;
    async fn get_fee_structure(&self, id: EntityId) -> DomainResult<FeeStructure>;
    async fn update_fee_structure(
        &self,
        id: EntityId,
        cmd: UpdateFeeStructureCommand,
    ) -> DomainResult<FeeStructure>;
    async fn delete_fee_structure(&self, id: EntityId) -> DomainResult<()>;
    async fn list_fee_structures(
        &self,
        params: FeeStructureListParams,
    ) -> DomainResult<PaginatedResult<FeeStructure>>;
    async fn generate_invoices(&self, cmd: GenerateInvoicesCommand) -> DomainResult<Vec<Invoice>>;
    async fn get_invoice(&self, id: EntityId) -> DomainResult<Invoice>;
    async fn list_invoices(
        &self,
        params: InvoiceListParams,
    ) -> DomainResult<PaginatedResult<Invoice>>;
    async fn record_payment(&self, cmd: RecordPaymentCommand) -> DomainResult<Payment>;
    async fn get_payment(&self, id: EntityId) -> DomainResult<Payment>;
    async fn list_payments(
        &self,
        params: PaymentListParams,
    ) -> DomainResult<PaginatedResult<Payment>>;
    async fn get_student_account(&self, student_id: EntityId) -> DomainResult<StudentAccount>;
    async fn get_student_balance(&self, student_id: EntityId) -> DomainResult<Money>;
    async fn get_outstanding_invoices(&self, student_id: EntityId) -> DomainResult<Vec<Invoice>>;
    async fn generate_receipt(&self, payment_id: EntityId) -> DomainResult<Receipt>;
    async fn get_receipt(&self, id: EntityId) -> DomainResult<Receipt>;
    async fn apply_fee_waiver(&self, cmd: ApplyFeeWaiverCommand) -> DomainResult<()>;
    async fn get_financial_report(
        &self,
        params: FinancialReportParams,
    ) -> DomainResult<FinancialReport>;
    async fn export_financial_data(&self, params: FinancialExportParams) -> DomainResult<Vec<u8>>;
    async fn process_refund(&self, cmd: ProcessRefundCommand) -> DomainResult<Payment>;
}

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
pub struct GenerateInvoicesCommand {
    pub program_id: EntityId,
    pub academic_year_id: EntityId,
    pub fee_structure_ids: Vec<EntityId>,
    pub student_ids: Option<Vec<EntityId>>,
    pub due_date: Option<NaiveDate>,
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
