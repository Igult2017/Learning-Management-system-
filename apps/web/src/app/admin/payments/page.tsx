"use client";

import { useEffect, useState } from "react";
import {
  listPayments,
  createPayment,
  Payment,
  PaymentCreateData,
} from "@/lib/api";

export default function PaymentsPage() {
  const [payments, setPayments] = useState<Payment[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<PaymentCreateData>({
    invoice_id: "",
    amount: "0",
    method: "bank_transfer",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadPayments();
  }, []);

  const loadPayments = async () => {
    try {
      const res = await listPayments(1, 50);
      setPayments(res.data);
    } catch (err: any) {
      console.error("Failed to load payments:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createPayment({
        invoice_id: formData.invoice_id,
        amount: parseFloat(formData.amount) || 0,
        method: formData.method,
      });
      setSuccess("Payment recorded successfully!");
      setShowCreate(false);
      setFormData({ invoice_id: "", amount: "0", method: "bank_transfer" });
      loadPayments();
    } catch (err: any) {
      setError(err.message || "Failed to record payment");
    }
  };

  const handleChange = (key: keyof PaymentCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading payments...</div>;

  return (
    <div className="admin-page payments-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Payments</h1>
          <p>Monitor student payments and track outstanding balances.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Record Payment
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Record New Payment</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Invoice ID</label>
                <input
                  type="text"
                  name="invoice_id"
                  value={formData.invoice_id}
                  onChange={(e) => handleChange("invoice_id", e.target.value)}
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
                <label>Payment Method</label>
                <select
                  name="method"
                  value={formData.method}
                  onChange={(e) => handleChange("method", e.target.value)}
                >
                  <option value="bank_transfer">Bank Transfer</option>
                  <option value="mpesa">M-Pesa</option>
                  <option value="cash">Cash</option>
                  <option value="check">Check</option>
                  <option value="mobile_money">Mobile Money</option>
                </select>
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Record Payment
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
              <th>Payment ID</th>
              <th>Invoice ID</th>
              <th>Amount</th>
              <th>Method</th>
              <th>Paid At</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {payments.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No payments found.
                </td>
              </tr>
            ) : (
              payments.map((pay) => (
                <tr key={pay.id}>
                  <td>{pay.id}</td>
                  <td>{pay.invoice_id}</td>
                  <td>${pay.amount.toLocaleString()}</td>
                  <td>{pay.method}</td>
                  <td>{new Date(pay.paid_at).toLocaleDateString()}</td>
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
