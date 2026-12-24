"use client";

import { useEffect, useState } from "react";

export default function AuditLogsPage() {
  const [logs, setLogs] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setTimeout(() => {
      setLogs([
        {
          id: "1",
          user: "Admin",
          action: "Created course CS101",
          timestamp: new Date(Date.now() - 3600000).toISOString(),
          resource: "Course",
          status: "Success",
        },
        {
          id: "2",
          user: "Admin",
          action: "Registered student STU001",
          timestamp: new Date(Date.now() - 7200000).toISOString(),
          resource: "Student",
          status: "Success",
        },
        {
          id: "3",
          user: "Admin",
          action: "Updated fee structure",
          timestamp: new Date(Date.now() - 86400000).toISOString(),
          resource: "Fee",
          status: "Success",
        },
        {
          id: "4",
          user: "Admin",
          action: "Sent bulk SMS",
          timestamp: new Date(Date.now() - 86400000 * 2).toISOString(),
          resource: "Communication",
          status: "Success",
        },
        {
          id: "5",
          user: "Admin",
          action: "Deleted inactive user",
          timestamp: new Date(Date.now() - 86400000 * 3).toISOString(),
          resource: "User",
          status: "Success",
        },
      ]);
      setLoading(false);
    }, 500);
  }, []);

  if (loading) return <div className="loading">Loading audit logs...</div>;

  return (
    <div className="admin-page audit-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Activity Logs & Audit Trails</h1>
          <p>View system activity logs and audit trails.</p>
        </div>
      </div>

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>User</th>
              <th>Action</th>
              <th>Resource</th>
              <th>Status</th>
              <th>Timestamp</th>
            </tr>
          </thead>
          <tbody>
            {logs.map((log) => (
              <tr key={log.id}>
                <td>{log.user}</td>
                <td>{log.action}</td>
                <td>{log.resource}</td>
                <td>
                  <span className={`status-badge ${log.status.toLowerCase()}`}>
                    {log.status}
                  </span>
                </td>
                <td>{new Date(log.timestamp).toLocaleString()}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
