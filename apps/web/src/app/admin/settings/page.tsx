"use client";

import { useEffect, useState } from "react";

export default function SettingsPage() {
  return (
    <div className="admin-page settings-page">
      <div className="page-header">
        <div className="header-content">
          <h1>System Settings</h1>
          <p>Configure institutional settings and administration.</p>
        </div>
      </div>

      <div className="settings-grid">
        <div className="setting-card">
          <h3>School Profile & Branding</h3>
          <p>Configure school/college profile and branding settings.</p>
          <Link href="/admin/settings/profile" className="btn btn-primary">
            Configure
          </Link>
        </div>
        <div className="setting-card">
          <h3>User Roles & Permissions</h3>
          <p>Manage administrator, instructor, and parent roles.</p>
          <Link href="/admin/settings/roles" className="btn btn-primary">
            Configure
          </Link>
        </div>
        <div className="setting-card">
          <h3>Academic Configuration</h3>
          <p>Configure academic settings and grading systems.</p>
          <Link href="/admin/settings/academic" className="btn btn-primary">
            Configure
          </Link>
        </div>
        <div className="setting-card">
          <h3>Payment Gateway</h3>
          <p>Configure M-Pesa and bank payment integration.</p>
          <Link href="/admin/settings/payment" className="btn btn-primary">
            Configure
          </Link>
        </div>
        <div className="setting-card">
          <h3>Communication Settings</h3>
          <p>Configure email, SMS, and WhatsApp integration.</p>
          <Link
            href="/admin/settings/communication"
            className="btn btn-primary"
          >
            Configure
          </Link>
        </div>
        <div className="setting-card">
          <h3>Security & Access Control</h3>
          <p>Manage security policies and access control.</p>
          <Link href="/admin/settings/security" className="btn btn-primary">
            Configure
          </Link>
        </div>
        <div className="setting-card">
          <h3>Activity Logs & Audit</h3>
          <p>View system activity logs and audit trails.</p>
          <Link href="/admin/settings/audit" className="btn btn-primary">
            View Logs
          </Link>
        </div>
        <div className="setting-card">
          <h3>Data Backup & Recovery</h3>
          <p>Manage data backup and recovery operations.</p>
          <Link href="/admin/settings/backup" className="btn btn-primary">
            Configure
          </Link>
        </div>
      </div>
    </div>
  );
}
