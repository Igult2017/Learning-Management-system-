"use client";

import { useEffect, useState } from "react";

export default function CourseReportsPage() {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    setTimeout(() => {
      setStats({
        totalCourses: 12,
        activeCourses: 10,
        byDepartment: [
          { name: "Computer Science", count: 5 },
          { name: "Business", count: 3 },
          { name: "Engineering", count: 2 },
          { name: "Liberal Arts", count: 2 },
        ],
      });
      setLoading(false);
    }, 500);
  }, []);

  if (loading) return <div className="loading">Loading course reports...</div>;

  return (
    <div className="admin-page reports-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Course Enrollment Reports</h1>
          <p>View course enrollment statistics.</p>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-value">{stats.totalCourses}</div>
          <div className="stat-label">Total Courses</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{stats.activeCourses}</div>
          <div className="stat-label">Active Courses</div>
        </div>
      </div>

      <div className="report-section">
        <h2>Courses by Department</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Department</th>
                <th>Courses</th>
              </tr>
            </thead>
            <tbody>
              {stats.byDepartment.map((dept: any) => (
                <tr key={dept.name}>
                  <td>{dept.name}</td>
                  <td>{dept.count}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
