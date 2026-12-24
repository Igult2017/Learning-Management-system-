"use client";

import { useEffect, useState } from "react";

export default function AcademicReportsPage() {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    setTimeout(() => {
      setStats({
        averageGPA: 3.4,
        passRate: 87,
        byGrade: [
          { grade: "A", count: 45, percentage: 30 },
          { grade: "B", count: 62, percentage: 41 },
          { grade: "C", count: 30, percentage: 20 },
          { grade: "D", count: 8, percentage: 5 },
          { grade: "F", count: 5, percentage: 4 },
        ],
      });
      setLoading(false);
    }, 500);
  }, []);

  if (loading)
    return <div className="loading">Loading academic reports...</div>;

  return (
    <div className="admin-page reports-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Academic Performance Reports</h1>
          <p>View student examination results and class performance.</p>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-value">{stats.averageGPA}</div>
          <div className="stat-label">Average GPA</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{stats.passRate}%</div>
          <div className="stat-label">Pass Rate</div>
        </div>
      </div>

      <div className="report-section">
        <h2>Grade Distribution</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Grade</th>
                <th>Students</th>
                <th>Percentage</th>
              </tr>
            </thead>
            <tbody>
              {stats.byGrade.map((g: any) => (
                <tr key={g.grade}>
                  <td>
                    <strong>{g.grade}</strong>
                  </td>
                  <td>{g.count}</td>
                  <td>{g.percentage}%</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
