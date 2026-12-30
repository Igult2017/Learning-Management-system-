"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { getAdminStats, listCourses, AdminStats, CourseData } from "@/lib/api";

interface RecentActivity {
  id: string;
  type:
    "user" | "course" | "assignment" | "discussion" | "fee" | "announcement";
  title: string;
  actor: string;
  timestamp: string;
}

export default function AdminDashboardPage() {
  const [stats, setStats] = useState<AdminStats | null>(null);
  const [activities, setActivities] = useState<RecentActivity[]>([]);
  const [courses, setCourses] = useState<CourseData[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    const loadData = async () => {
      try {
        const [statsData, coursesData] = await Promise.all([
          getAdminStats(),
          listCourses(1, 6),
        ]);

        if (!cancelled) {
          setStats(statsData.data);
          setCourses(coursesData.data);
          setError(null);
        }
      } catch (err: any) {
        if (!cancelled) {
          setError(err.message || "Failed to load dashboard data");
        }
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    };

    loadData();

    return () => {
      cancelled = true;
    };
  }, []);

  const recentActivities: RecentActivity[] = [
    {
      id: "1",
      type: "user",
      title: "New student registered",
      actor: "System",
      timestamp: new Date(Date.now() - 3600000).toISOString(),
    },
    {
      id: "2",
      type: "course",
      title: "New course created",
      actor: "System",
      timestamp: new Date(Date.now() - 7200000).toISOString(),
    },
    {
      id: "3",
      type: "assignment",
      title: "Assignment submitted",
      actor: "System",
      timestamp: new Date(Date.now() - 86400000 * 0.5).toISOString(),
    },
  ];

  if (loading) {
    return (
      <div className="admin-dashboard">
        <div className="dashboard-header">
          <div className="header-content">
            <div className="header-left">
              <h1>Admin Dashboard</h1>
              <p>System overview and management</p>
            </div>
            <div className="header-actions">
              <button className="btn btn-primary">
                <span>+</span> Create New
              </button>
              <button className="btn btn-outline">
                <span>⚙</span> Settings
              </button>
            </div>
          </div>
        </div>
        <div className="loading-state">
          <div className="loading-spinner"></div>
          <p>Loading admin dashboard...</p>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="admin-dashboard">
        <div className="dashboard-header">
          <div className="header-content">
            <div className="header-left">
              <h1>Admin Dashboard</h1>
              <p>System overview and management</p>
            </div>
            <div className="header-actions">
              <button className="btn btn-primary">
                <span>+</span> Create New
              </button>
              <button className="btn btn-outline">
                <span>⚙</span> Settings
              </button>
            </div>
          </div>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  return (
    <div className="admin-dashboard">
      <div className="dashboard-header">
        <div className="header-content">
          <div className="header-left">
            <h1>Admin Dashboard</h1>
            <p>System overview and management</p>
          </div>
            <div className="header-actions">
              <button className="btn btn-primary">
                <span>+</span> Create New
              </button>
              <a href="/admin/communication-history" className="btn btn-secondary">
                <span>📤</span> Communication
              </a>
              <a href="/finance/dashboard" className="btn btn-secondary">
                <span>💰</span> Finance
              </a>
              <button className="btn btn-outline">
                <span>⚙</span> Settings
              </button>
            </div>
        </div>
      </div>

      <div className="dashboard-content">
        <div className="stats-grid">
          <div className="stat-card">
            <div className="stat-value">{stats.totalUsers}</div>
            <div className="stat-label">Total Users</div>
            <div className="stat-trend positive">+12% this month</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.totalStudents}</div>
            <div className="stat-label">Students</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.totalInstructors}</div>
            <div className="stat-label">Instructors</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.totalParents}</div>
            <div className="stat-label">Parents</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.totalCourses}</div>
            <div className="stat-label">Active Courses</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.totalClasses}</div>
            <div className="stat-label">Active Classes</div>
          </div>
            <div className="stat-card">
              <div className="stat-value">
                ${stats.feeCollection.toLocaleString()}
              </div>
              <div className="stat-label">Fee Collection</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">
                ${stats.outstandingBalances.toLocaleString()}
              </div>
              <div className="stat-label">Outstanding Balances</div>
            </div>
        </div>

        <section className="dashboard-section">
          <div className="section-header">
            <h2>Recent Activity</h2>
            <a href="#" className="view-all">
              View all activity
            </a>
          </div>
          <div className="activity-list">
            {recentActivities.map((activity) => (
              <div key={activity.id} className="activity-item">
                <div className="activity-icon">
                  <span>{getActivityIcon(activity.type)}</span>
                </div>
                <div className="activity-info">
                  <span className="actor">{activity.actor}</span>
                  <span className="action">{activity.title}</span>
                </div>
                <span className="time">
                  {new Date(activity.timestamp).toLocaleDateString()}
                </span>
              </div>
            ))}
          </div>
        </section>

        <section className="courses-section">
          <div className="section-header">
            <h2>Recent Courses</h2>
            <a href="/admin/courses" className="view-all">
              View all courses <span>→</span>
            </a>
          </div>
          <div className="courses-grid">
            {courses.length === 0 ? (
              <div className="empty-state">
                <p>No courses found.</p>
              </div>
            ) : (
              courses.map((course) => (
                <div key={course.id} className="course-card">
                  <div className="course-info">
                    <h3>{course.title}</h3>
                    <span className="course-code">{course.code}</span>
                  </div>
                  <div className="course-stats">
                    <span>{course.studentCount} students</span>
                    <span>{course.assignmentCount} assignments</span>
                    <span>{course.discussionCount} discussions</span>
                  </div>
                  <div className="course-actions">
                    <Link
                      href={`/admin/courses/${course.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button className="btn btn-sm btn-outline">Edit</button>
                  </div>
                </div>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
}

function getActivityIcon(type: string) {
  const icons: Record<string, string> = {
    user: "👤",
    course: "📚",
    assignment: "📝",
    discussion: "💬",
    fee: "💰",
    announcement: "📢",
  };
  return icons[type] || "📄";
}
