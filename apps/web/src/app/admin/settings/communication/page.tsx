"use client";

export default function CommunicationSettingsPage() {
  return (
    <div className="admin-page settings-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Communication Settings</h1>
          <p>Configure email, SMS, and WhatsApp integration settings.</p>
        </div>
      </div>

      <div className="settings-form">
        <div className="form-section">
          <h3>Email Configuration</h3>
          <div className="form-group">
            <label>SMTP Host</label>
            <input type="text" placeholder="smtp.example.com" />
          </div>
          <div className="form-group">
            <label>SMTP Port</label>
            <input type="number" defaultValue="587" />
          </div>
          <div className="form-group">
            <label>From Email</label>
            <input type="email" placeholder="noreply@school.edu" />
          </div>
        </div>

        <div className="form-section">
          <h3>SMS Configuration</h3>
          <div className="form-group">
            <label>SMS Provider</label>
            <select className="form-select">
              <option value="twilio">Twilio</option>
              <option value="africas_talking">Africa's Talking</option>
              <option value="other">Other</option>
            </select>
          </div>
          <div className="form-group">
            <label>API Key</label>
            <input type="password" placeholder="Enter SMS API key" />
          </div>
          <div className="form-group">
            <label>Sender ID</label>
            <input type="text" placeholder="SCHOOL" />
          </div>
        </div>

        <div className="form-section">
          <h3>WhatsApp Configuration</h3>
          <div className="form-group">
            <label>WhatsApp Business API Token</label>
            <input type="password" placeholder="Enter WhatsApp API token" />
          </div>
          <div className="form-group">
            <label>Phone Number ID</label>
            <input type="text" placeholder="Enter phone number ID" />
          </div>
        </div>

        <div className="form-actions">
          <button className="btn btn-primary">
            Save Communication Configuration
          </button>
        </div>
      </div>
    </div>
  );
}
