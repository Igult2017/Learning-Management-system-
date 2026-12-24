"use client";

import { useEffect, useState } from "react";

export default function FeesReportsPage() {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    setTimeout(() => {
      setStats({
        totalCollected: 1250000,
        outstanding: 180000,
        collectionRate: 87,
        byMonth: [
          { month: "Jan", collected: 200000 },
          { month: "Feb", collected: 250000 },
          { month: "Mar", collected: 300000 },
          { month: "Apr", collected: 500000 },
        ],
      });
      setLoading(false);
    }, 500);
  }, []);

  if (loading) return <div className="loading">Loading fee reports...</div>;

  return (
    <div className="admin-page reports-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Fee Collection Reports</h1>
          <p>View fee collection and payment reports.</p>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-value">
            ${stats.totalCollected.toLocaleString()}
          </div>
          <div className="stat-label">Total Collected</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">
            ${stats.outstanding.toLocaleString()}
          </div>
          <div className="stat-label">Outstanding Balances</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{stats.collectionRate}%</div>
          <div className="stat-label">Collection Rate</div>
        </div>
      </div>

      <div className="report-section">
        <h2>Collection by Month</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Month</th>
                <th>Collected</th>
              </tr>
            </thead>
            <tbody>
              {stats.byMonth.map((m: any) => (
                <tr key={m.month}>
                  <td>{m.month}</td>
                  <td>${m.collected.toLocaleString()}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
