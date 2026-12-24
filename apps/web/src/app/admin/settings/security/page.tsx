"use client";

export default function SecuritySettingsPage() {
  return (
    <div className="admin-page settings-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Security & Access Control</h1>
          <p>Manage security policies and access control.</p>
        </div>
      </div>

      <div className="settings-form">
        <div className="form-section">
          <h3>Authentication</h3>
          <div className="form-group">
            <label>Session Timeout (minutes)</label>
            <input type="number" defaultValue="60" min="5" />
          </div>
          <div className="form-group">
            <label>Max Login Attempts</label>
            <input type="number" defaultValue="5" min="1" />
          </div>
          <div className="form-group">
            <label>Two-Factor Authentication</label>
            <select className="form-select">
              <option value="disabled">Disabled</option>
              <option value="optional">Optional</option>
              <option value="required">Required</option>
            </select>
          </div>
        </div>

        <div className="form-section">
          <h3>Access Control</h3>
          <div className="form-group">
            <label>Registration</label>
            <select className="form-select">
              <option value="open">Open Registration</option>
              <option value="invite_only">Invite Only</option>
              <option value="closed">Closed</option>
            </select>
          </div>
          <div className="form-group">
            <label>Default User Role</label>
            <select className="form-select">
              <option value="student">Student</option>
              <option value="instructor">Instructor</option>
              <option value="parent">Parent</option>
            </select>
          </div>
        </div>

        <div className="form-actions">
          <button className="btn btn-primary">
            Save Security Configuration
          </button>
        </div>
      </div>
    </div>
  );
}
