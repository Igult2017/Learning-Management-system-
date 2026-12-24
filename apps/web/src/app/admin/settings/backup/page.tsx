'use client';

import { useEffect, useState } from 'react';

export default function BackupPage() {
  const [loading, setLoading] = useState(false);
  const [lastBackup, setLastBackup] = useState<string | null>('2024-12-20 03:00 AM');

  const handleBackup = async () => {
    setLoading(true);
    await new Promise(r => setTimeout(r, 3000));
    setLastBackup(new Date().toLocaleString());
    setLoading(false);
  };

  return (
    <div className="admin-page backup-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Data Backup & Recovery</h1>
          <p>Manage data backup and recovery operations.</p>
        </div>
      </div>

      <div className="backup-card">
        <h3>Backup Status</h3>
        <p>Last backup: {lastBackup}</p>
        <button className="btn btn-primary" onClick={handleBackup} disabled={loading}>
          {loading ? 'Creating Backup...' : 'Create Backup Now'}
        </button>
      </div>

      <div className="backup-options">
        <div className="option-card">
          <h4>Automatic Backup</h4>
          <p>Enable automatic daily backups at 3:00 AM.</p>
          <label className="toggle-switch">
            <input type="checkbox" defaultChecked />
            <span className="toggle-slider"></span>
          </label>
        </div>
        <div className="option-card">
          <h4>Backup Retention</h3>
          <p>Keep backups for 30 days.</p>
          <select className="form-select">
            <option value="7">7 days</option>
            <option value="30">30 days</option>
            <option value="90">90 days</option>
          </select>
        </div>
      </div>
    </div>
  );
}