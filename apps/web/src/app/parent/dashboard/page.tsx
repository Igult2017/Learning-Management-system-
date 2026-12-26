'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  getParentDashboard,
  ParentDashboard,
  ParentChild,
} from '@/lib/api';

const ChildCard = ({ child, currency }: { child: ParentChild; currency: string }) => {
  return (
    <div className="child-card">
      <div className="child-header">
        <div className="child-info">
          <h3>{child.name}</h3>
          <span className="reg-number">{child.registration_number}</span>
        </div>
        <span className={`status-badge ${child.status.toLowerCase()}`}>
          {child.status}
        </span>
      </div>

      <div className="child-stats">
        <div className="stat-item">
          <span className="stat-label">Outstanding Balance</span>
          <span className="stat-value">
            {currency} {child.outstanding_balance.toLocaleString()}
          </span>
        </div>
        <div className="stat-item">
          <span className="stat-label">Enrolled Courses</span>
          <span className="stat-value">{child.courses.length}</span>
        </div>
      </div>

      <div className="child-actions">
        <Link
          href={`/parent/children/${child.id}`}
          className="btn btn-primary"
        >
          View Details
        </Link>
      </div>
    </div>
  );
};

const CourseCard = ({ course, studentName, currency }: {
  course: any;
  studentName: string;
  currency: string;
}) => {
  return (
    <div className="course-card">
      <div className="course-info">
        <h4>{course.name}</h4>
        <span className="course-code">{course.code}</span>
        <p>Student: {studentName}</p>
      </div>
      <div className="course-grade">
        {course.grade !== undefined ? (
          <div className={`grade-badge grade-${course.grade.charAt(0).toLowerCase()}`}>
            {course.grade}
          </div>
        ) : (
          <span className="grade-not-graded">Not graded</span>
        )}
        {course.score !== undefined && course.max_score !== undefined && (
          <span className="score">
            {course.score} / {course.max_score}
          </span>
        )}
      </div>
    </div>
  );
};

export default function ParentDashboardPage() {
  const [dashboard, setDashboard] = useState<ParentDashboard | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadDashboard();
  }, []);

  const loadDashboard = async () => {
    try {
      const data = await getParentDashboard();
      setDashboard(data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load parent dashboard');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="parent-dashboard">
        <div className="page-header">
          <h1>Parent Dashboard</h1>
        </div>
        <div className="loading">Loading parent dashboard...</div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="parent-dashboard">
        <div className="page-header">
          <h1>Parent Dashboard</h1>
        </div>
        <div className="alert alert-error">{error}</div>
        <a href="/parent/login" className="btn btn-primary">
          Back to Login
        </a>
      </div>
    );
  }

  if (!dashboard) {
    return (
      <div className="parent-dashboard">
        <div className="page-header">
          <h1>Parent Dashboard</h1>
        </div>
        <div className="empty-state">
          <p>No parent data available.</p>
        </div>
        <a href="/parent/login" className="btn btn-primary">
          Login Again
        </a>
      </div>
    );
  }

  const totalChildren = dashboard.children.length;
  const totalCourses = dashboard.children.reduce(
    (sum, c) => sum + c.courses.length,
    0,
  );
  const totalOutstanding = dashboard.total_outstanding_balance;

  return (
    <div className="parent-dashboard">
      <div className="page-header">
        <div className="header-content">
          <h1>Parent Dashboard</h1>
          <p>
            Monitor your children's academic progress, fees, and performance.
          </p>
        </div>
        <div className="header-actions">
          <a href="/parent/payments" className="btn btn-primary">
            Make Payment
          </a>
          <a href="/parent/login" className="btn btn-secondary">
            Sign Out
          </a>
        </div>
      </div>

      <div className="parent-info">
        <h2>Welcome, {dashboard.parent_name}</h2>
        <p>
          You are monitoring {totalChildren} child{totalChildren !== 1 ? 'ren' : ''}
          across {totalCourses} course enrollments.
        </p>
      </div>

      <div className="balance-summary">
        <div className="stat-card balance-card">
          <h3>Total Outstanding Balance</h3>
          <div className="balance-amount">
            {dashboard.currency} {totalOutstanding.toLocaleString()}
          </div>
          <p>
            {totalOutstanding > 0 ? 'Payments due' : 'All fees paid up to date'}
          </p>
          {totalOutstanding > 0 && (
            <a href="/parent/payments" className="btn btn-primary">
              Make Payment
            </a>
          )}
        </div>
      </div>

      <section className="children-section">
        <div className="section-header">
          <h2>Your Children ({totalChildren})</h2>
        </div>

        <div className="children-grid">
          {dashboard.children.length === 0 ? (
            <div className="empty-state">
              <p>No children linked to your account.</p>
            </div>
          ) : (
            dashboard.children.map((child) => (
              <ChildCard key={child.id} child={child} currency={dashboard.currency} />
            ))
          )}
        </div>
      </section>

      <section className="courses-section">
        <div className="section-header">
          <h2>All Courses</h2>
          <p>
            View all courses your children are enrolled in, along with their
            current grades.
          </p>
        </div>

        <div className="courses-grid">
          {dashboard.children.flatMap((c) =>
            c.courses.map((course) => (
              <CourseCard
                key={`${c.id}-${course.id}`}
                course={course}
                studentName={c.name}
                currency={dashboard.currency}
              />
            ))
          )}
        </div>
      </section>

      <section className="fees-section">
        <div className="section-header">
          <h2>Fee Payments & Arrears</h2>
          <p>View outstanding fees and make payments.</p>
        </div>

        <div className="fees-summary">
          <div className="stat-card">
            <h3>Total Outstanding</h3>
            <div className="amount">
              {dashboard.currency} {totalOutstanding.toLocaleString()}
            </div>
            <p className={totalOutstanding > 0 ? 'text-warning' : 'text-success'}>
              {totalOutstanding > 0 ? 'Amount due' : 'All clear'}
            </p>
          </div>
          <div className="stat-card">
            <h3>Children with Balance</h3>
            <div className="amount">
              {dashboard.children.filter((c) => c.outstanding_balance > 0).length}
            </div>
            <p>of {totalChildren} children have outstanding fees</p>
          </div>
        </div>

        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Student</th>
                <th>Course</th>
                <th>Amount</th>
                <th>Status</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {dashboard.children.flatMap((c) =>
                c.courses.map((course) => (
                  <tr key={`${c.id}-${course.id}`}>
                    <td>{c.name}</td>
                    <td>{course.name} ({course.code})</td>
                    <td>{dashboard.currency} 0.00</td>
                    <td>
                      <span className={`status-badge ${course.grade ? 'completed' : 'active'}`}>
                        {course.grade ? 'Completed' : 'Active'}
                      </span>
                    </td>
                    <td>
                      <Link
                        href={`/parent/payments?child=${c.id}&course=${course.id}`}
                        className="btn btn-sm btn-primary"
                      >
                        Pay
                      </Link>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}
