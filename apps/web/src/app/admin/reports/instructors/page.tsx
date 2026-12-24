"use client";

import { useEffect, useState } from "react";

export default function InstructorReportsPage() {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    setTimeout(() => {
      setStats({
        totalInstructors: 30,
        activeInstructors: 28,
        byDepartment: [
          { name: "Computer Science", count: 12 },
          { name: "Business", count: 8 },
          { name: "Engineering", count: 6 },
          { name: "Liberal Arts", count: 4 },
        ],
        coursesPerInstructor: 4.5,
      });
      setLoading(false);
    }, 500);
  }, []);

  if (loading)
    return <div className="loading">Loading instructor reports...</div>;

  return (
    <div className="admin-page reports-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Instructor Reports</h1>
          <p>View instructor activity and performance reports.</p>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-value">{stats.totalInstructors}</div>
          <div className="stat-label">Total Instructors</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{stats.activeInstructors}</div>
          <div className="stat-label">Active Instructors</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{stats.coursesPerInstructor}</div>
          <div className="stat-label">Avg Courses per Instructor</div>
        </div>
      </div>

      <div className="report-section">
        <h2>Instructors by Department</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Department</th>
                <th>Instructors</th>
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
