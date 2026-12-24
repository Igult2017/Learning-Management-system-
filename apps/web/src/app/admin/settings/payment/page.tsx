"use client";

export default function PaymentSettingsPage() {
  return (
    <div className="admin-page settings-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Payment Gateway Configuration</h1>
          <p>Configure M-Pesa and bank payment integration.</p>
        </div>
      </div>

      <div className="settings-form">
        <div className="form-section">
          <h3>M-Pesa Integration</h3>
          <div className="form-group">
            <label>Business Short Code</label>
            <input type="text" placeholder="e.g. 174379" />
          </div>
          <div className="form-group">
            <label>Passkey</label>
            <input type="password" placeholder="Enter M-Pesa passkey" />
          </div>
          <div className="form-group">
            <label>API Endpoint</label>
            <input type="text" placeholder="https://api.safaricom.co.ke" />
          </div>
        </div>

        <div className="form-section">
          <h3>Bank Payment</h3>
          <div className="form-group">
            <label>Bank Name</label>
            <input type="text" placeholder="Enter bank name" />
          </div>
          <div className="form-group">
            <label>Account Number</label>
            <input type="text" placeholder="Enter account number" />
          </div>
          <div className="form-group">
            <label>Branch Code</label>
            <input type="text" placeholder="Enter branch code" />
          </div>
        </div>

        <div className="form-actions">
          <button className="btn btn-primary">
            Save Payment Configuration
          </button>
        </div>
      </div>
    </div>
  );
}
