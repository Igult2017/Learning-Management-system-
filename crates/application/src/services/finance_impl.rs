//! Finance Service Implementation

use crate::common::{
    FeeStructure, FeeStructureCreateData, FeeStructureFilters, FeeStructureListParams,
    InvoiceCreateData, InvoiceFilters, InvoiceListParams,
    Payment, PaymentCreateData, PaymentFilters, PaymentListParams,
    Receipt, ReceiptFilters, ReceiptListParams,
    StudentAccount, StudentAccountFilters, StudentAccountListParams,
    PaginatedResult, Pagination, EntityId, Money,
};
use crate::services::finance::{CreateInvoiceCommand, GenerateInvoicesCommand, ApplyFeeWaiverCommand, FinancialReportParams, FinancialExportParams, FinancialReport};
use domain::Invoice;
use crate::services::finance::*;
use crate::ports::{FeeStructureRepository, InvoiceRepository, PaymentRepository, ReceiptRepository, StudentAccountRepository};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use rand::Rng;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use uuid::Uuid;

/// Finance Service Implementation
pub struct FinanceServiceImpl {
    pool: PgPool,
    fee_structure_repo: Arc<dyn FeeStructureRepository>,
    invoice_repo: Arc<dyn InvoiceRepository>,
    payment_repo: Arc<dyn PaymentRepository>,
    receipt_repo: Arc<dyn ReceiptRepository>,
    student_account_repo: Arc<dyn StudentAccountRepository>,
}

impl FinanceServiceImpl {
    pub fn new(
        pool: PgPool,
        fee_structure_repo: Arc<dyn FeeStructureRepository>,
        invoice_repo: Arc<dyn InvoiceRepository>,
        payment_repo: Arc<dyn PaymentRepository>,
        receipt_repo: Arc<dyn ReceiptRepository>,
        student_account_repo: Arc<dyn StudentAccountRepository>,
    ) -> Self {
        Self {
            pool,
            fee_structure_repo,
            invoice_repo,
            payment_repo,
            receipt_repo,
            student_account_repo,
        }
    }
}

#[async_trait]
impl FinanceService for FinanceServiceImpl {
    // --- Fee Structures ---

    async fn create_fee_structure(
        &self,
        cmd: CreateFeeStructureCommand,
    ) -> DomainResult<FeeStructure> {
        let fee_structure = FeeStructure {
            id: EntityId::new(),
            program_id: cmd.program_id,
            fee_type: cmd.fee_type,
            amount: cmd.amount,
            currency: cmd.currency.unwrap_or_else(|| "USD".to_string()),
            academic_year_id: cmd.academic_year_id,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        // TODO: Insert into database
        // sqlx::query!("INSERT INTO fee_structures ...").execute(&self.pool).await?;

        Ok(fee_structure)
    }

    async fn get_fee_structure(&self, id: EntityId) -> DomainResult<FeeStructure> {
        self.fee_structure_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Fee structure not found".into()))
    }

    async fn update_fee_structure(
        &self,
        id: EntityId,
        cmd: UpdateFeeStructureCommand,
    ) -> DomainResult<FeeStructure> {
        let mut fee_structure = self.fee_structure_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Fee structure not found".into()))?;

        if let Some(program_id) = cmd.program_id {
            fee_structure.program_id = Some(program_id);
        }
        if let Some(fee_type) = cmd.fee_type {
            fee_structure.fee_type = fee_type;
        }
        if let Some(amount) = cmd.amount {
            fee_structure.amount = amount;
        }
        if let Some(currency) = cmd.currency {
            fee_structure.currency = currency;
        }
        if let Some(academic_year_id) = cmd.academic_year_id {
            fee_structure.academic_year_id = Some(academic_year_id);
        }

        fee_structure.updated_at = Utc::now();
        fee_structure.version += 1;

        self.fee_structure_repo.update(&fee_structure).await
    }

    async fn delete_fee_structure(&self, id: EntityId) -> DomainResult<()> {
        self.fee_structure_repo.delete(id).await
    }

    async fn list_fee_structures(
        &self,
        params: FeeStructureListParams,
    ) -> DomainResult<PaginatedResult<FeeStructure>> {
        self.fee_structure_repo.list(params).await
    }

    // --- Invoices ---

    async fn create_invoice(
        &self,
        cmd: CreateInvoiceCommand,
    ) -> DomainResult<Invoice> {
        let invoice = Invoice {
            id: EntityId::new(),
            student_account_id: cmd.student_account_id,
            fee_structure_id: cmd.fee_structure_id,
            amount: cmd.amount,
            currency: cmd.currency.unwrap_or_else(|| "USD".to_string()),
            status: "Draft".to_string(),
            due_date: cmd.due_date,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        self.invoice_repo.create(&invoice).await
    }

    async fn get_invoice(&self, id: EntityId) -> DomainResult<Invoice> {
        self.invoice_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Invoice not found".into()))
    }

    async fn list_invoices(
        &self,
        params: InvoiceListParams,
    ) -> DomainResult<PaginatedResult<Invoice>> {
        self.invoice_repo.list(params).await
    }

    async fn generate_invoices(
        &self,
        cmd: GenerateInvoicesCommand,
    ) -> DomainResult<Vec<Invoice>> {
        // TODO: Implement student lookup by program_id
        // For now return empty
        Ok(vec![])
    }

    // --- Payments ---

    async fn record_payment(
        &self,
        cmd: RecordPaymentCommand,
    ) -> DomainResult<Payment> {
        let payment = Payment {
            id: EntityId::new(),
            invoice_id: cmd.invoice_id,
            amount: cmd.amount,
            currency: cmd.currency.unwrap_or_else(|| "USD".to_string()),
            payment_method: cmd.payment_method,
            payment_reference: cmd.payment_reference,
            status: "Completed".to_string(),
            paid_at: Utc::now(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        let created = self.payment_repo.create(&payment).await?;

        // Update invoice status
        let mut invoice = self.invoice_repo.get_by_id(cmd.invoice_id).await?
            .ok_or(DomainError::NotFound("Invoice not found".into()))?;
        invoice.status = "Paid".to_string();
        invoice.updated_at = Utc::now();
        invoice.version += 1;
        self.invoice_repo.update(&invoice).await?;

        Ok(created)
    }

    async fn get_payment(&self, id: EntityId) -> DomainResult<Payment> {
        self.payment_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Payment not found".into()))
    }

    async fn list_payments(
        &self,
        params: PaymentListParams,
    ) -> DomainResult<PaginatedResult<Payment>> {
        self.payment_repo.list(params).await
    }

    // --- Receipts ---

    async fn generate_receipt(&self, payment_id: EntityId) -> DomainResult<Receipt> {
        let payment = self.payment_repo
            .get_by_id(payment_id)
            .await?
            .ok_or(DomainError::NotFound("Payment not found".into()))?;

        let receipt = Receipt {
            id: EntityId::new(),
            payment_id,
            receipt_number: format!("RCP-{}-{:06}", Utc::now().format("%Y%m%d"), rand::thread_rng().gen::<u32>() % 1000000),
            amount: payment.amount,
            issued_at: Utc::now(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        self.receipt_repo.create(&receipt).await
    }

    async fn get_receipt(&self, id: EntityId) -> DomainResult<Receipt> {
        self.receipt_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Receipt not found".into()))
    }

    async fn list_receipts(
        &self,
        params: ReceiptListParams,
    ) -> DomainResult<PaginatedResult<Receipt>> {
        self.receipt_repo.list(params).await
    }

    // --- Student Accounts ---

    async fn get_student_account(&self, student_id: EntityId) -> DomainResult<StudentAccount> {
        self.student_account_repo
            .get_by_student_id(student_id)
            .await?
            .ok_or(DomainError::NotFound("Student account not found".into()))
    }

    async fn get_student_balance(&self, student_id: EntityId) -> DomainResult<Money> {
        let account = self.student_account_repo
            .get_by_student_id(student_id)
            .await?
            .ok_or(DomainError::NotFound("Student account not found".into()))?;

        Ok(Money {
            amount: account.balance,
            currency: account.currency,
        })
    }

    async fn get_outstanding_invoices(
        &self,
        student_id: EntityId,
    ) -> DomainResult<Vec<Invoice>> {
        let account = self.student_account_repo
            .get_by_student_id(student_id)
            .await?;

        if let Some(acc) = account {
            self.invoice_repo.get_student_invoices(acc.id).await
        } else {
            Ok(vec![])
        }
    }

    // --- Fee Waivers ---

    async fn apply_fee_waiver(
        &self,
        cmd: ApplyFeeWaiverCommand,
    ) -> DomainResult<()> {
        // TODO: Implement fee waiver logic
        // This would create a credit/adjustment on the student's account
        Ok(())
    }

    // --- Reports ---

    async fn get_financial_report(
        &self,
        params: FinancialReportParams,
    ) -> DomainResult<FinancialReport> {
        // TODO: Generate financial report from database
        // For now return mock data
        Ok(FinancialReport {
            total_revenue: 0,
            total_outstanding: 0,
            total_refunds: 0,
            fee_collection_rate: 0.0,
            by_fee_type: vec![],
            by_program: vec![],
            recent_payments: vec![],
        })
    }

    async fn export_financial_data(
        &self,
        params: FinancialExportParams,
    ) -> DomainResult<Vec<u8>> {
        // TODO: Export financial data (CSV/Excel/PDF)
        // For now return empty CSV
        Ok(b"".to_vec())
    }

    async fn process_refund(
        &self,
        cmd: ProcessRefundCommand,
    ) -> DomainResult<Payment> {
        // Get the original payment
        let payment = self.payment_repo
            .get_by_id(cmd.payment_id)
            .await?
            .ok_or(DomainError::NotFound("Payment not found".into()))?;

        // Check if refund amount is valid
        if cmd.amount.amount > payment.amount {
            return Err(DomainError::Validation("Refund amount cannot exceed payment amount".into()));
        }

        // Check if already refunded
        let existing_refunds = self.payment_repo
            .get_invoice_payments(payment.invoice_id)
            .await?
            .into_iter()
            .filter(|p| p.status == "Refunded")
            .fold(0, |acc, p| acc + p.amount);

        if existing_refunds + cmd.amount.amount > payment.amount {
            return Err(DomainError::Validation("Total refunds would exceed payment amount".into()));
        }

        // Create refund payment
        let refund = Payment {
            id: EntityId::new(),
            invoice_id: payment.invoice_id,
            amount: cmd.amount.amount,
            currency: payment.currency.clone(),
            payment_method: payment.payment_method.clone(),
            payment_reference: Some(format!("REFUND-{}", Uuid::new_v4())),
            status: "Refunded".to_string(),
            paid_at: Utc::now(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        let created = self.payment_repo.create(&refund).await?;

        // Update invoice status if fully refunded
        let total_refunded = existing_refunds + cmd.amount.amount;
        let invoice = self.invoice_repo
            .get_by_id(payment.invoice_id)
            .await?
            .ok_or(DomainError::NotFound("Invoice not found".into()))?;

        if total_refunded >= invoice.amount {
            let mut updated_invoice = invoice;
            updated_invoice.status = "Refunded".to_string();
            updated_invoice.updated_at = Utc::now();
            updated_invoice.version += 1;
            self.invoice_repo.update(&updated_invoice).await?;
        }

        Ok(created)
    }
}