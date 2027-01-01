//! Finance and Payment Services

use crate::common::{
    AccountFilters, AccountListParams, AccountStatus, CreateBudgetAllocationCommand,
    CreateBudgetCommand, CreateChartOfAccountsCommand, CreateFinancialCategoryCommand,
    CreateFinancialItemCommand, CreateIncomeSourceCommand, CreateJournalEntryCommand,
    CreatePayrollRecordCommand, CreatePurchaseOrderCommand, CreateScholarshipCommand,
    CreateSponsorCommand, CreateSponsorshipAllocationCommand, CreateSupplierCommand,
    EntityId, ExportFormat, FeeStructure,
    FeeStructureFilters, FeeStructureListParams, FeeType, FinancialCategoryFilters,
    FinancialCategoryListParams, FinancialItemFilters, FinancialItemListParams,
    IncomeSourceFilters, IncomeSourceListParams,
    Invoice, InvoiceFilters,
    InvoiceListParams, Money, PaginatedResult, Pagination, Payment, PaymentFilters,
    PaymentListParams, PaymentMethod, PaymentStatus, Percentage, Receipt, ReceiptFilters,
    ReceiptListParams, Sort, StudentAccount,
    UpdateBudgetCommand, UpdateChartOfAccountsCommand, UpdateFinancialCategoryCommand,
    UpdateFinancialItemCommand, UpdateIncomeSourceCommand,
    UpdatePayrollRecordCommand, UpdatePurchaseOrderCommand, UpdateScholarshipCommand,
    UpdateSponsorCommand, UpdateSupplierCommand,
    ChartOfAccountsListParams, JournalEntryListParams, BudgetListParams,
    ScholarshipListParams, SponsorListParams,
    PayrollRecordListParams, SupplierListParams, PurchaseOrderListParams,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::{
    entities::*,
    FinancialCategory, FinancialItem, IncomeSource, ChartOfAccounts,
    JournalEntry, Budget, BudgetAllocation, Scholarship, Sponsor,
    SponsorshipAllocation, PayrollRecord, Supplier, PurchaseOrder,
};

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
    async fn create_invoice(&self, cmd: CreateInvoiceCommand) -> DomainResult<Invoice>;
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
    async fn list_receipts(
        &self,
        params: ReceiptListParams,
    ) -> DomainResult<PaginatedResult<Receipt>>;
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
pub struct CreateInvoiceCommand {
    pub student_account_id: EntityId,
    pub fee_structure_id: EntityId,
    pub amount: Money,
    pub currency: Option<String>,
    pub due_date: NaiveDate,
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

// ============================================================================
// Additional Finance Service Methods for Dynamic Configuration,
// Accounting, Budgeting, Scholarships, Payroll, Procurement
// ============================================================================

// --- FinancialCategory ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FinancialCategoryResponse {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub category_type: String,
    pub parent_id: Option<EntityId>,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// --- FinancialItem ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FinancialItemResponse {
    pub id: EntityId,
    pub category_id: Option<EntityId>,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub default_amount: Option<i64>,
    pub currency: String,
    pub is_mandatory: bool,
    pub is_recurring: bool,
    pub is_one_time: bool,
    pub is_optional: bool,
    pub charge_rule: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// --- IncomeSource ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IncomeSourceResponse {
    pub id: EntityId,
    pub name: String,
    pub source_type: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// --- ChartOfAccounts ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChartOfAccountsResponse {
    pub id: EntityId,
    pub account_code: String,
    pub account_name: String,
    pub account_type: String,
    pub parent_id: Option<EntityId>,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// --- JournalEntry ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct JournalEntryResponse {
    pub id: EntityId,
    pub entry_number: String,
    pub account_id: EntityId,
    pub transaction_type: String,
    pub amount: i64,
    pub description: String,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub status: String,
    pub posted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

// --- Budget ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BudgetResponse {
    pub id: EntityId,
    pub name: String,
    pub budget_year: i32,
    pub department_id: Option<EntityId>,
    pub program_id: Option<EntityId>,
    pub total_amount: i64,
    pub status: String,
    pub description: Option<String>,
    pub approved_by: Option<EntityId>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

// --- Scholarship ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScholarshipResponse {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub total_amount: i64,
    pub awarded_amount: i64,
    pub status: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub eligibility_criteria: Option<String>,
    pub created_at: DateTime<Utc>,
}

// --- Sponsor ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SponsorResponse {
    pub id: EntityId,
    pub name: String,
    pub sponsor_type: String,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// --- PayrollRecord ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PayrollRecordResponse {
    pub id: EntityId,
    pub staff_id: EntityId,
    pub pay_period_start: DateTime<Utc>,
    pub pay_period_end: DateTime<Utc>,
    pub basic_salary: i64,
    pub allowances: i64,
    pub deductions: i64,
    pub net_pay: i64,
    pub status: String,
    pub paid_at: Option<DateTime<Utc>>,
    pub payment_reference: Option<String>,
    pub created_at: DateTime<Utc>,
}

// --- Supplier ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SupplierResponse {
    pub id: EntityId,
    pub name: String,
    pub supplier_type: String,
    pub contact_email: Option<String>,
    pub contact_phone: Option<String>,
    pub address: Option<String>,
    pub tax_id: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

// --- PurchaseOrder ---

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PurchaseOrderResponse {
    pub id: EntityId,
    pub supplier_id: EntityId,
    pub order_number: String,
    pub total_amount: i64,
    pub status: String,
    pub order_date: DateTime<Utc>,
    pub expected_delivery: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub description: Option<String>,
    pub approved_by: Option<EntityId>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

// Add new methods to the FinanceService trait
#[async_trait]
pub trait FinanceServiceExtended: Send + Sync {
    // FinancialCategory
    async fn create_financial_category(
        &self,
        cmd: CreateFinancialCategoryCommand,
    ) -> DomainResult<FinancialCategoryResponse>;
    async fn get_financial_category(&self, id: EntityId) -> DomainResult<FinancialCategoryResponse>;
    async fn update_financial_category(
        &self,
        id: EntityId,
        cmd: UpdateFinancialCategoryCommand,
    ) -> DomainResult<FinancialCategoryResponse>;
    async fn delete_financial_category(&self, id: EntityId) -> DomainResult<()>;
    async fn list_financial_categories(
        &self,
        params: FinancialCategoryListParams,
    ) -> DomainResult<PaginatedResult<FinancialCategoryResponse>>;

    // FinancialItem
    async fn create_financial_item(
        &self,
        cmd: CreateFinancialItemCommand,
    ) -> DomainResult<FinancialItemResponse>;
    async fn get_financial_item(&self, id: EntityId) -> DomainResult<FinancialItemResponse>;
    async fn update_financial_item(
        &self,
        id: EntityId,
        cmd: UpdateFinancialItemCommand,
    ) -> DomainResult<FinancialItemResponse>;
    async fn delete_financial_item(&self, id: EntityId) -> DomainResult<()>;
    async fn list_financial_items(
        &self,
        params: FinancialItemListParams,
    ) -> DomainResult<PaginatedResult<FinancialItemResponse>>;

    // IncomeSource
    async fn create_income_source(
        &self,
        cmd: CreateIncomeSourceCommand,
    ) -> DomainResult<IncomeSourceResponse>;
    async fn get_income_source(&self, id: EntityId) -> DomainResult<IncomeSourceResponse>;
    async fn update_income_source(
        &self,
        id: EntityId,
        cmd: UpdateIncomeSourceCommand,
    ) -> DomainResult<IncomeSourceResponse>;
    async fn delete_income_source(&self, id: EntityId) -> DomainResult<()>;
    async fn list_income_sources(
        &self,
        params: IncomeSourceListParams,
    ) -> DomainResult<PaginatedResult<IncomeSourceResponse>>;

    // ChartOfAccounts
    async fn create_chart_of_accounts(
        &self,
        cmd: CreateChartOfAccountsCommand,
    ) -> DomainResult<ChartOfAccountsResponse>;
    async fn get_chart_of_accounts(&self, id: EntityId) -> DomainResult<ChartOfAccountsResponse>;
    async fn update_chart_of_accounts(
        &self,
        id: EntityId,
        cmd: UpdateChartOfAccountsCommand,
    ) -> DomainResult<ChartOfAccountsResponse>;
    async fn delete_chart_of_accounts(&self, id: EntityId) -> DomainResult<()>;
    async fn list_chart_of_accounts(
        &self,
        params: ChartOfAccountsListParams,
    ) -> DomainResult<PaginatedResult<ChartOfAccountsResponse>>;

    // JournalEntry
    async fn create_journal_entry(
        &self,
        cmd: CreateJournalEntryCommand,
    ) -> DomainResult<JournalEntryResponse>;
    async fn get_journal_entry(&self, id: EntityId) -> DomainResult<JournalEntryResponse>;
    async fn list_journal_entries(
        &self,
        params: JournalEntryListParams,
    ) -> DomainResult<PaginatedResult<JournalEntryResponse>>;

    // Budget
    async fn create_budget(&self, cmd: CreateBudgetCommand) -> DomainResult<BudgetResponse>;
    async fn get_budget(&self, id: EntityId) -> DomainResult<BudgetResponse>;
    async fn update_budget(
        &self,
        id: EntityId,
        cmd: UpdateBudgetCommand,
    ) -> DomainResult<BudgetResponse>;
    async fn delete_budget(&self, id: EntityId) -> DomainResult<()>;
    async fn list_budgets(
        &self,
        params: BudgetListParams,
    ) -> DomainResult<PaginatedResult<BudgetResponse>>;

    // BudgetAllocation
    async fn create_budget_allocation(
        &self,
        cmd: CreateBudgetAllocationCommand,
    ) -> DomainResult<()>;

    // Scholarship
    async fn create_scholarship(
        &self,
        cmd: CreateScholarshipCommand,
    ) -> DomainResult<ScholarshipResponse>;
    async fn get_scholarship(&self, id: EntityId) -> DomainResult<ScholarshipResponse>;
    async fn update_scholarship(
        &self,
        id: EntityId,
        cmd: UpdateScholarshipCommand,
    ) -> DomainResult<ScholarshipResponse>;
    async fn delete_scholarship(&self, id: EntityId) -> DomainResult<()>;
    async fn list_scholarships(
        &self,
        params: ScholarshipListParams,
    ) -> DomainResult<PaginatedResult<ScholarshipResponse>>;

    // Sponsor
    async fn create_sponsor(&self, cmd: CreateSponsorCommand) -> DomainResult<SponsorResponse>;
    async fn get_sponsor(&self, id: EntityId) -> DomainResult<SponsorResponse>;
    async fn update_sponsor(
        &self,
        id: EntityId,
        cmd: UpdateSponsorCommand,
    ) -> DomainResult<SponsorResponse>;
    async fn delete_sponsor(&self, id: EntityId) -> DomainResult<()>;
    async fn list_sponsors(
        &self,
        params: SponsorListParams,
    ) -> DomainResult<PaginatedResult<SponsorResponse>>;

    // SponsorshipAllocation
    async fn create_sponsorship_allocation(
        &self,
        cmd: CreateSponsorshipAllocationCommand,
    ) -> DomainResult<()>;

    // PayrollRecord
    async fn create_payroll_record(
        &self,
        cmd: CreatePayrollRecordCommand,
    ) -> DomainResult<PayrollRecordResponse>;
    async fn get_payroll_record(&self, id: EntityId) -> DomainResult<PayrollRecordResponse>;
    async fn update_payroll_record(
        &self,
        id: EntityId,
        cmd: UpdatePayrollRecordCommand,
    ) -> DomainResult<PayrollRecordResponse>;
    async fn delete_payroll_record(&self, id: EntityId) -> DomainResult<()>;
    async fn list_payroll_records(
        &self,
        params: PayrollRecordListParams,
    ) -> DomainResult<PaginatedResult<PayrollRecordResponse>>;

    // Supplier
    async fn create_supplier(&self, cmd: CreateSupplierCommand) -> DomainResult<SupplierResponse>;
    async fn get_supplier(&self, id: EntityId) -> DomainResult<SupplierResponse>;
    async fn update_supplier(
        &self,
        id: EntityId,
        cmd: UpdateSupplierCommand,
    ) -> DomainResult<SupplierResponse>;
    async fn delete_supplier(&self, id: EntityId) -> DomainResult<()>;
    async fn list_suppliers(
        &self,
        params: SupplierListParams,
    ) -> DomainResult<PaginatedResult<SupplierResponse>>;

    // PurchaseOrder
    async fn create_purchase_order(
        &self,
        cmd: CreatePurchaseOrderCommand,
    ) -> DomainResult<PurchaseOrderResponse>;
    async fn get_purchase_order(&self, id: EntityId) -> DomainResult<PurchaseOrderResponse>;
    async fn update_purchase_order(
        &self,
        id: EntityId,
        cmd: UpdatePurchaseOrderCommand,
    ) -> DomainResult<PurchaseOrderResponse>;
    async fn delete_purchase_order(&self, id: EntityId) -> DomainResult<()>;
    async fn list_purchase_orders(
        &self,
        params: PurchaseOrderListParams,
    ) -> DomainResult<PaginatedResult<PurchaseOrderResponse>>;
}
