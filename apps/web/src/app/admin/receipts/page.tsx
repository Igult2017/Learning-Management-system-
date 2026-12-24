"use client";

import { useEffect, useState } from "react";
import { listReceipts, Receipt } from "@/lib/api";

export default function ReceiptsPage() {
  const [receipts, setReceipts] = useState<Receipt[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadReceipts();
  }, []);

  const loadReceipts = async () => {
    try {
      const res = await listReceipts(1, 50);
      setReceipts(res.data);
    } catch (err: any) {
      console.error("Failed to load receipts:", err);
    } finally {
      setLoading(false);
    }
  };

  if (loading) return <div className="loading">Loading receipts...</div>;

  return (
    <div className="admin-page receipts-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Receipts</h1>
          <p>Generate and view payment receipts.</p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary">
            <span>🖨</span> Print Receipt
          </button>
        </div>
      </div>

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Receipt #</th>
              <th>Payment ID</th>
              <th>Amount</th>
              <th>Issued At</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {receipts.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No receipts found.
                </td>
              </tr>
            ) : (
              receipts.map((rcpt) => (
                <tr key={rcpt.id}>
                  <td>{rcpt.receipt_number}</td>
                  <td>{rcpt.payment_id}</td>
                  <td>${rcpt.amount.toLocaleString()}</td>
                  <td>{new Date(rcpt.issued_at).toLocaleDateString()}</td>
                  <td>
                    <button className="btn btn-sm btn-outline">Download</button>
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
