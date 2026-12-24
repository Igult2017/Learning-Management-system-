"use client";

import { useEffect, useState } from "react";

export default function AttendanceReportsPage() {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    setTimeout(() => {
      setStats({
        overallAttendance: 92,
        byCourse: [
          { name: "CS101", attendance: 95 },
          { name: "CS201", attendance: 89 },
          { name: "CS301", attendance: 91 },
          { name: "CS302", attendance: 94 },
        ],
      });
      setLoading(false);
    }, 500);
  }, []);

  if (loading)
    return <div className="loading">Loading attendance reports...</div>;

  return (
    <div className="admin-page reports-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Attendance Reports</h1>
          <p>View attendance records and participation statistics.</p>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-value">{stats.overallAttendance}%</div>
          <div className="stat-label">Overall Attendance</div>
        </div>
      </div>

      <div className="report-section">
        <h2>Attendance by Course</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Course</th>
                <th>Attendance Rate</th>
              </tr>
            </thead>
            <tbody>
              {stats.byCourse.map((c: any) => (
                <tr key={c.name}>
                  <td>{c.name}</td>
                  <td>{c.attendance}%</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
