"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  getFinancialReport,
  listFeeStructures,
  listInvoices,
  listPayments,
  listStudentAccounts,
  FinancialReport,
  FeeStructure,
  Invoice,
  Payment,
  StudentAccount,
} from "@/lib/api";

const CurrencyFormatter = ({ amount, currency = "₦" }: { amount: number; currency?: string }) => (
  <span>{currency} {amount.toLocaleString()}</span>
);

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    paid: "badge-success",
    pending: "badge-warning",
    failed: "badge-error",
    refunded: "badge-info",
    draft: "badge-default",
    published: "badge-success",
    active: "badge-success",
    inactive: "badge-default",
  };
  return (
    <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function FinanceDashboardPage() {
  const [report, setReport] = useState<FinancialReport | null>(null);
  const [feeStructures, setFeeStructures] = useState<FeeStructure[]>([]);
  const [recentInvoices, setRecentInvoices] = useState<Invoice[]>([]);
  const [recentPayments, setRecentPayments] = useState<Payment[]>([]);
  const [studentAccounts, setStudentAccounts] = useState<StudentAccount[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    try {
      const [reportData, feeStructuresData, invoicesData, paymentsData, accountsData] = await Promise.all([
        getFinancialReport(),
        listFeeStructures(1, 10),
        listInvoices(1, 10),
        listPayments(1, 10),
        listStudentAccounts(1, 10),
      ]);
      setReport(reportData);
      setFeeStructures(feeStructuresData.data);
      setRecentInvoices(invoicesData.data);
      setRecentPayments(paymentsData.data);
      setStudentAccounts(accountsData.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || "Failed to load finance dashboard");
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="finance-dashboard">
        <div className="page-header">
          <h1>Finance Dashboard</h1>
          <p>Financial overview and management</p>
        </div>
        <div className="loading">Loading finance dashboard...</div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="finance-dashboard">
        <div className="page-header">
          <h1>Finance Dashboard</h1>
          <p>Financial overview and management</p>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  const totalOutstanding = studentAccounts.reduce((sum, acc) => sum + (acc.balance > 0 ? acc.balance : 0), 0);

  return (
    <div className="finance-dashboard">
      <div className="page-header">
        <div className="header-content">
          <h1>Finance Dashboard</h1>
          <p>Financial overview, fee management, and payment tracking</p>
        </div>
        <div className="header-actions">
          <Link href="/finance/fee-structures" className="btn btn-primary">
            <span>➕</span> Add Fee Structure
          </Link>
          <Link href="/finance/invoices/generate" className="btn btn-secondary">
            <span>📄</span> Generate Invoices
          </Link>
          <button className="btn btn-outline" onClick={exportReport}>
            <span>📥</span> Export Report
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      {/* Key Metrics */}
      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-icon revenue">💰</div>
          <div className="stat-info">
            <h3>Total Revenue</h3>
            <CurrencyFormatter amount={report?.total_revenue || 0} />
          </div>
        </div>
        <div className="stat-card">
          <div className="stat-icon outstanding">⚠️</div>
          <div className="stat-info">
            <h3>Outstanding</h3>
            <CurrencyFormatter amount={report?.total_outstanding || 0} />
          </div>
        </div>
        <div className="stat-card">
          <div className="stat-icon refunds">↩️</div>
          <div className="stat-info">
            <h3>Refunds</h3>
            <CurrencyFormatter amount={report?.total_refunds || 0} />
          </div>
        </div>
        <div className="stat-card">
          <div className="stat-icon rate">📊</div>
          <div className="stat-info">
            <h3>Collection Rate</h3>
            <span className="stat-value">
              {report?.fee_collection_rate || 0}%
            </span>
          </div>
        </div>
      </div>

      <div className="dashboard-grid">
        {/* Fee Structures */}
        <section className="dashboard-section">
          <div className="section-header">
            <h2>Fee Structures</h2>
            <Link href="/finance/fee-structures" className="view-all">View All</Link>
          </div>
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Fee Type</th>
                  <th>Program</th>
                  <th>Amount</th>
                  <th>Academic Year</th>
                  <th>Status</th>
                </tr>
              </thead>
              <tbody>
                {feeStructures.length === 0 ? (
                  <tr><td colSpan={5} className="empty">No fee structures</td></tr>
                ) : (
                  feeStructures.map((fs) => (
                    <tr key={fs.id}>
                      <td>{fs.fee_type}</td>
                      <td>{fs.program_id || "All Programs"}</td>
                      <td><CurrencyFormatter amount={fs.amount} currency={fs.currency} /></td>
                      <td>{fs.academic_year_id || "Current"}</td>
                      <td><StatusBadge status="active" /></td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </section>

        {/* Student Accounts with Outstanding Balance */}
        <section className="dashboard-section">
          <div className="section-header">
            <h2>Students with Outstanding Balance</h2>
            <Link href="/finance/student-accounts" className="view-all">View All</Link>
          </div>
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Student</th>
                  <th>Email</th>
                  <th>Outstanding</th>
                  <th>Invoices</th>
                  <th>Action</th>
                </tr>
              </thead>
              <tbody>
                {studentAccounts
                  .filter((a) => a.balance > 0)
                  .slice(0, 10)
                  .map((acc) => (
                    <tr key={acc.id}>
                      <td>{acc.student_name}</td>
                      <td>{acc.student_email}</td>
                      <td><CurrencyFormatter amount={acc.balance} currency={acc.currency} /></td>
                      <td>{acc.outstanding_invoices.length}</td>
                      <td>
                        <Link href={`/finance/student-accounts/${acc.id}`} className="btn btn-sm btn-primary">
                          View
                        </Link>
                      </td>
                    </tr>
                  ))}
                {studentAccounts.filter((a) => a.balance > 0).length === 0 && (
                  <tr><td colSpan={5} className="empty success">All accounts up to date!</td></tr>
                )}
              </tbody>
            </table>
          </div>
        </section>

        {/* Recent Invoices */}
        <section className="dashboard-section">
          <div className="section-header">
            <h2>Recent Invoices</h2>
            <Link href="/finance/invoices" className="view-all">View All</Link>
          </div>
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Invoice #</th>
                  <th>Student</th>
                  <th>Amount</th>
                  <th>Status</th>
                  <th>Due Date</th>
                </tr>
              </thead>
              <tbody>
                {recentInvoices.length === 0 ? (
                  <tr><td colSpan={5} className="empty">No invoices</td></tr>
                ) : (
                  recentInvoices.map((inv) => (
                    <tr key={inv.id}>
                      <td>{inv.id.slice(0, 8)}...</td>
                      <td>{inv.student_account_id}</td>
                      <td><CurrencyFormatter amount={inv.amount} /></td>
                      <td><StatusBadge status={inv.status} /></td>
                      <td>{inv.due_date ? new Date(inv.due_date).toLocaleDateString() : "-"}</td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </section>

        {/* Recent Payments */}
        <section className="dashboard-section">
          <div className="section-header">
            <h2>Recent Payments</h2>
            <Link href="/finance/payments" className="view-all">View All</Link>
          </div>
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Payment #</th>
                  <th>Invoice</th>
                  <th>Amount</th>
                  <th>Method</th>
                  <th>Date</th>
                </tr>
              </thead>
              <tbody>
                {recentPayments.length === 0 ? (
                  <tr><td colSpan={5} className="empty">No payments</td></tr>
                ) : (
                  recentPayments.map((pay) => (
                    <tr key={pay.id}>
                      <td>{pay.id.slice(0, 8)}...</td>
                      <td>{pay.invoice_id.slice(0, 8)}...</td>
                      <td><CurrencyFormatter amount={pay.amount} /></td>
                      <td>{pay.method}</td>
                      <td>{new Date(pay.paid_at).toLocaleDateString()}</td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </section>

        {/* Revenue by Fee Type */}
        {report?.by_fee_type && report.by_fee_type.length > 0 && (
          <section className="dashboard-section full-width">
            <h2>Revenue by Fee Type</h2>
            <div className="table-container">
              <table>
                <thead>
                  <tr>
                    <th>Fee Type</th>
                    <th>Collected</th>
                    <th>Outstanding</th>
                    <th>Collection Rate</th>
                  </tr>
                </thead>
                <tbody>
                  {report.by_fee_type.map((item) => (
                    <tr key={item.fee_type}>
                      <td>{item.fee_type}</td>
                      <td><CurrencyFormatter amount={item.collected} /></td>
                      <td><CurrencyFormatter amount={item.outstanding} /></td>
                      <td>
                        {item.collected + item.outstanding > 0
                          ? `${((item.collected / (item.collected + item.outstanding)) * 100).toFixed(1)}%`
                          : "0%"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>
        )}

        {/* Revenue by Program */}
        {report?.by_program && report.by_program.length > 0 && (
          <section className="dashboard-section full-width">
            <h2>Revenue by Program</h2>
            <div className="table-container">
              <table>
                <thead>
                  <tr>
                    <th>Program</th>
                    <th>Collected</th>
                    <th>Outstanding</th>
                    <th>Collection Rate</th>
                  </tr>
                </thead>
                <tbody>
                  {report.by_program.map((item) => (
                    <tr key={item.program_id}>
                      <td>{item.program_name}</td>
                      <td><CurrencyFormatter amount={item.collected} /></td>
                      <td><CurrencyFormatter amount={item.outstanding} /></td>
                      <td>
                        {item.collected + item.outstanding > 0
                          ? `${((item.collected / (item.collected + item.outstanding)) * 100).toFixed(1)}%`
                          : "0%"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>
        )}
      </div>
    </div>
  );
}

function exportReport() {
  // Trigger download
  const link = document.createElement("a");
  link.href = "/api/backend/finance/export?format=csv";
  link.download = `finance-report-${new Date().toISOString().split("T")[0]}.csv`;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
}