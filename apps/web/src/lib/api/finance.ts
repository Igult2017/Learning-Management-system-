// Finance API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface FeeStructure {
  id: string;
  program_id?: string;
  fee_type: string;
  amount: number;
  currency: string;
  academic_year_id?: string;
  created_at: string;
}

export interface FeeStructureCreateData {
  program_id?: string;
  fee_type: string;
  amount: number;
  currency: string;
  academic_year_id?: string;
}

export interface Invoice {
  id: string;
  student_account_id: string;
  amount: number;
  status: string;
  due_date?: string;
  created_at: string;
}

export interface InvoiceCreateData {
  student_account_id: string;
  amount: number;
  due_date: string;
}

export interface Payment {
  id: string;
  invoice_id: string;
  amount: number;
  method: string;
  paid_at: string;
  created_at: string;
}

export interface PaymentCreateData {
  invoice_id: string;
  amount: number;
  method: string;
}

export interface Receipt {
  id: string;
  payment_id: string;
  receipt_number: string;
  amount: number;
  issued_at: string;
}

export interface FinancialReport {
  total_revenue: number;
  total_outstanding: number;
  total_refunds: number;
  fee_collection_rate: number;
  by_fee_type: Array<{
    fee_type: string;
    collected: number;
    outstanding: number;
  }>;
  by_program: Array<{
    program_id: string;
    program_name: string;
    collected: number;
    outstanding: number;
  }>;
  recent_payments: Array<{
    id: string;
    student_name: string;
    amount: number;
    method: string;
    paid_at: string;
  }>;
}

export interface StudentAccount {
  id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  balance: number;
  currency: string;
  outstanding_invoices: Invoice[];
}

/**
 * Get fee structures
 */
export async function listFeeStructures(
  page = 1,
  perPage = 20,
): Promise<{ data: FeeStructure[]; total: number }> {
  return apiFetch(`/finance/fee-structures?page=${page}&per_page=${perPage}`);
}

/**
 * Create fee structure
 */
export async function createFeeStructure(
  data: FeeStructureCreateData,
): Promise<{ data: FeeStructure }> {
  return apiFetch("/finance/fee-structures", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get invoices
 */
export async function listInvoices(
  page = 1,
  perPage = 20,
): Promise<{ data: Invoice[]; total: number }> {
  return apiFetch(`/finance/invoices?page=${page}&per_page=${perPage}`);
}

/**
 * Generate invoices
 */
export async function generateInvoices(
  data: { student_ids?: string[]; program_id?: string; fee_structure_id: string },
): Promise<{ data: Invoice[] }> {
  return apiFetch("/finance/invoices/generate", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get payments
 */
export async function listPayments(
  page = 1,
  perPage = 20,
): Promise<{ data: Payment[]; total: number }> {
  return apiFetch(`/finance/payments?page=${page}&per_page=${perPage}`);
}

/**
 * Record payment
 */
export async function recordPayment(
  data: PaymentCreateData,
): Promise<{ data: Payment }> {
  return apiFetch("/finance/payments", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get receipts
 */
export async function listReceipts(
  page = 1,
  perPage = 20,
): Promise<{ data: Receipt[]; total: number }> {
  return apiFetch(`/finance/receipts?page=${page}&per_page=${perPage}`);
}

/**
 * Get financial report
 */
export async function getFinancialReport(): Promise<FinancialReport> {
  return apiFetch("/finance/reports");
}

/**
 * Get student accounts with balances
 */
export async function listStudentAccounts(
  page = 1,
  perPage = 20,
): Promise<{ data: StudentAccount[]; total: number }> {
  return apiFetch(`/finance/student-accounts?page=${page}&per_page=${perPage}`);
}

/**
 * Get student balance
 */
export async function getStudentBalance(studentId: string): Promise<{ balance: number; currency: string }> {
  return apiFetch(`/finance/student/${studentId}/balance`);
}

/**
 * Get outstanding invoices for student
 */
export async function getOutstandingInvoices(studentId: string): Promise<{ data: Invoice[] }> {
  return apiFetch(`/finance/student/${studentId}/outstanding`);
}

/**
 * Generate receipt for payment
 */
export async function generateReceipt(paymentId: string): Promise<{ data: Receipt }> {
  return apiFetch(`/finance/payments/${paymentId}/receipt`, {
    method: "POST",
  });
}

/**
 * Process refund
 */
export async function processRefund(
  data: { payment_id: string; amount: number; reason: string },
): Promise<{ data: Payment }> {
  return apiFetch("/finance/refund", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Apply fee waiver
 */
export async function applyFeeWaiver(
  data: { student_id: string; fee_structure_id: string; amount: number; reason: string },
): Promise<void> {
  await apiFetch("/finance/fee-waiver", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Export financial data
 */
export async function exportFinancialData(format: "csv" | "excel" | "pdf" = "csv"): Promise<Blob> {
  const res = await fetch(`/api/backend/finance/export?format=${format}`);
  if (!res.ok) throw new Error("Export failed");
  return res.blob();
}