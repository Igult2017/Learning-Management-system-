"use client";

import { useEffect, useState } from "react";
import {
  listInvoices,
  createInvoice,
  Invoice,
  InvoiceCreateData,
} from "@/lib/api";

export default function InvoicesPage() {
  const [invoices, setInvoices] = useState<Invoice[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<InvoiceCreateData>({
    student_account_id: "",
    amount: "0",
    due_date: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadInvoices();
  }, []);

  const loadInvoices = async () => {
    try {
      const res = await listInvoices(1, 50);
      setInvoices(res.data);
    } catch (err: any) {
      console.error("Failed to load invoices:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createInvoice({
        student_account_id: formData.student_account_id,
        amount: parseFloat(formData.amount) || 0,
        due_date: formData.due_date,
      });
      setSuccess("Invoice created successfully!");
      setShowCreate(false);
      setFormData({ student_account_id: "", amount: "0", due_date: "" });
      loadInvoices();
    } catch (err: any) {
      setError(err.message || "Failed to create invoice");
    }
  };

  const handleChange = (key: keyof InvoiceCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading invoices...</div>;

  return (
    <div className="admin-page invoices-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Invoices</h1>
          <p>Generate and manage student invoices.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Generate Invoice
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Generate New Invoice</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Student Account ID</label>
                <input
                  type="text"
                  name="student_account_id"
                  value={formData.student_account_id}
                  onChange={(e) =>
                    handleChange("student_account_id", e.target.value)
                  }
                  required
                />
              </div>
              <div className="form-group">
                <label>Amount</label>
                <input
                  type="number"
                  name="amount"
                  value={formData.amount}
                  onChange={(e) => handleChange("amount", e.target.value)}
                  min="0"
                  step="0.01"
                  required
                />
              </div>
              <div className="form-group">
                <label>Due Date</label>
                <input
                  type="date"
                  name="due_date"
                  value={formData.due_date}
                  onChange={(e) => handleChange("due_date", e.target.value)}
                  required
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Generate Invoice
              </button>
              <button
                type="button"
                className="btn btn-outline"
                onClick={() => setShowCreate(false)}
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Invoice ID</th>
              <th>Student Account</th>
              <th>Amount</th>
              <th>Status</th>
              <th>Due Date</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {invoices.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No invoices found.
                </td>
              </tr>
            ) : (
              invoices.map((inv) => (
                <tr key={inv.id}>
                  <td>{inv.id}</td>
                  <td>{inv.student_account_id}</td>
                  <td>${inv.amount.toLocaleString()}</td>
                  <td>
                    <span
                      className={`status-badge ${inv.status.toLowerCase()}`}
                    >
                      {inv.status}
                    </span>
                  </td>
                  <td>
                    {inv.due_date
                      ? new Date(inv.due_date).toLocaleDateString()
                      : "N/A"}
                  </td>
                  <td>
                    <button className="btn btn-sm btn-outline">View</button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
