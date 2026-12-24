"use client";

import { useEffect, useState } from "react";

export default function EnrollmentReportsPage() {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<any>(null);

  useEffect(() => {
    setTimeout(() => {
      setStats({
        totalStudents: 150,
        enrolledThisMonth: 24,
        byDepartment: [
          { name: "Computer Science", count: 45, percentage: 30 },
          { name: "Business Administration", count: 38, percentage: 25 },
          { name: "Engineering", count: 32, percentage: 21 },
          { name: "Liberal Arts", count: 35, percentage: 24 },
        ],
        bySemester: [
          { name: "Fall 2024", count: 85 },
          { name: "Spring 2025", count: 65 },
        ],
      });
      setLoading(false);
    }, 500);
  }, []);

  if (loading)
    return <div className="loading">Loading enrollment reports...</div>;

  return (
    <div className="admin-page reports-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Student Enrollment Reports</h1>
          <p>View student enrollment statistics and trends.</p>
        </div>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-value">{stats.totalStudents}</div>
          <div className="stat-label">Total Students</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{stats.enrolledThisMonth}</div>
          <div className="stat-label">Enrolled This Month</div>
        </div>
      </div>

      <div className="report-section">
        <h2>Enrollment by Department</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Department</th>
                <th>Students</th>
                <th>Percentage</th>
              </tr>
            </thead>
            <tbody>
              {stats.byDepartment.map((dept: any) => (
                <tr key={dept.name}>
                  <td>{dept.name}</td>
                  <td>{dept.count}</td>
                  <td>{dept.percentage}%</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      <div className="report-section">
        <h2>Enrollment by Semester</h2>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Semester</th>
                <th>Students</th>
              </tr>
            </thead>
            <tbody>
              {stats.bySemester.map((sem: any) => (
                <tr key={sem.name}>
                  <td>{sem.name}</td>
                  <td>{sem.count}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
