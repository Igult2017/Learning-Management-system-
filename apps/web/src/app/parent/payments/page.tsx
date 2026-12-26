'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { createPesapalPayment } from '@/lib/api';

export default function ParentPaymentsPage() {
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [paying, setPaying] = useState<string | null>(null);
  const [redirectUrl, setRedirectUrl] = useState<string | null>(null);
  const [selectedStudentId, setSelectedStudentId] = useState<string>('');
  const [amount, setAmount] = useState('');

  useEffect(() => {
    setLoading(false);
  }, []);

  const handleMakePayment = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!selectedStudentId || !amount) {
      setError('Please select a student and enter an amount');
      return;
    }

    setPaying(selectedStudentId);
    try {
      const response = await createPesapalPayment({
        invoice_id: `inv-${Date.now()}`,
        student_email: 'parent@intls.edu',
        student_phone: '+254700000000',
        student_first_name: 'Parent',
        student_last_name: 'User',
        student_country: 'KE',
        amount: parseFloat(amount),
        currency: 'KES',
        description: `Fee payment for student ${selectedStudentId}`,
        course_id: '',
      });

      setRedirectUrl(response.redirect_url);
      if (response.redirect_url) {
        window.location.href = response.redirect_url;
      }
    } catch (err: any) {
      setError(err.message || 'Failed to create payment');
      setPaying(null);
    }
  };

  if (loading) {
    return (
      <div className="parent-dashboard">
        <div className="page-header">
          <h1>Payments</h1>
        </div>
        <div className="loading">Loading payment information...</div>
      </div>
    );
  }

  return (
    <div className="parent-dashboard">
      <div className="page-header">
        <div className="header-content">
          <h1>Fee Payments</h1>
          <p>Pay school fees and view payment history.</p>
        </div>
        <div className="header-actions">
          <a href="/parent/dashboard" className="btn btn-secondary">
            Back to Dashboard
          </a>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="payment-form">
        <h2>Make a Payment</h2>
        <form onSubmit={handleMakePayment} className="payment-form-inner">
          <div className="form-grid">
            <div className="form-group">
              <label>Select Student</label>
              <select
                name="student_id"
                value={selectedStudentId}
                onChange={(e) => setSelectedStudentId(e.target.value)}
                required
              >
                <option value="">-- Select a student --</option>
                <option value="student-1">Alice Johnson - CS101</option>
                <option value="student-2">Bob Chen - CS201</option>
              </select>
            </div>
            <div className="form-group">
              <label>Amount (KES)</label>
              <input
                type="number"
                name="amount"
                value={amount}
                onChange={(e) => setAmount(e.target.value)}
                min="0"
                step="0.01"
                required
                placeholder="0.00"
              />
            </div>
          </div>
          <div className="form-actions">
            <button
              type="submit"
              className="btn btn-primary"
              disabled={paying || !selectedStudentId || !amount}
            >
              {paying === selectedStudentId ? 'Processing...' : 'Pay with Pesapal'}
            </button>
          </div>
        </form>
      </div>

      {redirectUrl && (
        <div className="payment-redirect">
          <h3>Redirecting to Pesapal...</h3>
          <p>You will be redirected to the Pesapal payment page shortly.</p>
          <p className="hint">
            If you are not redirected automatically, click the button below:
          </p>
          <button
            className="btn btn-primary"
            onClick={() => {
              window.location.href = redirectUrl;
            }}
          >
            Go to Pesapal Payment
          </button>
        </div>
      )}
    </div>
  );
}
