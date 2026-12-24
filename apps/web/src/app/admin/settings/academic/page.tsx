"use client";

export default function AcademicSettingsPage() {
  return (
    <div className="admin-page settings-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Academic Configuration</h1>
          <p>Configure academic settings and grading systems.</p>
        </div>
      </div>

      <div className="settings-form">
        <div className="form-section">
          <h3>Grading System</h3>
          <div className="form-group">
            <label>Grading Scale</label>
            <select className="form-select">
              <option value="letter">Letter Grade (A-F)</option>
              <option value="numeric">Numeric (0-100)</option>
              <option value="gpa">GPA Scale (0-4.0)</option>
            </select>
          </div>
          <div className="form-group">
            <label>Pass Mark (%)</label>
            <input type="number" defaultValue="60" min="0" max="100" />
          </div>
        </div>

        <div className="form-section">
          <h3>Academic Calendar</h3>
          <div className="form-group">
            <label>Default Academic Year</label>
            <select className="form-select">
              <option value="2024-2025">2024-2025</option>
              <option value="2025-2026">2025-2026</option>
            </select>
          </div>
          <div className="form-group">
            <label>Semester Type</label>
            <select className="form-select">
              <option value="semester">Semester</option>
              <option value="trimester">Trimester</option>
              <option value="quarter">Quarter</option>
            </select>
          </div>
        </div>

        <div className="form-actions">
          <button className="btn btn-primary">Save Configuration</button>
        </div>
      </div>
    </div>
  );
}
