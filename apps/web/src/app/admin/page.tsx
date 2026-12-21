'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface DashboardStats {
  totalUsers: number;
  totalStudents: number;
  totalLecturers: number;
  totalCourses: number;
  totalPrograms: number;
  totalDepartments: number;
  totalAssignments: number;
  totalDiscussions: number;
}

interface RecentActivity {
  id: string;
  type: 'user' | 'course' | 'assignment' | 'discussion';
  title: string;
  actor: string;
  timestamp: string;
}

export default function AdminDashboardPage() {
  const [stats, setStats] = useState<DashboardStats | null>(null);
  const [activities, setActivities] = useState<any[]>([]);
  const [courses, setCourses] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    // Mock data - in production, these come from API
    setStats({
      totalUsers: 156,
      totalStudents: 120,
      totalLecturers: 25,
      totalCourses: 12,
      totalPrograms: 8,
      totalDepartments: 4,
      totalAssignments: 45,
      totalDiscussions: 67,
    });

    setActivities([
      {
        id: '1',
        type: 'user',
        title: 'New student registered',
        actor: 'Emily Chen',
        timestamp: new Date(Date.now() - 3600000).toISOString(),
      },
      {
        id: '2',
        type: 'course',
        title: 'New course created',
        actor: 'Dr. Sarah Martinez',
        timestamp: new Date(Date.now() - 7200000).toISOString(),
      },
      {
        id: '3',
        type: 'assignment',
        title: 'Assignment submitted',
        actor: 'Michael Chen',
        timestamp: new Date(Date.now() - 86400000 * 0.5).toISOString(),
      },
      {
        id: '4',
        type: 'course',
        title: 'Course updated',
        actor': 'Dr. Emily Watson',
        timestamp: new Date(Date.now() - 86400000).toISOString(),
      },
      {
        id: '5',
        type: 'discussion',
        title: 'New discussion thread',
        actor: 'Marcus Johnson',
        timestamp: new Date(Date.now() - 86400000 * 1.5).toISOString(),
      },
    ]);

    setCourses([
      {
        id: 'course-1',
        title: 'Introduction to Computer Science',
        code: 'CS101',
        instructorName: 'Dr. Sarah Martinez',
        studentCount: 45,
        assignmentCount: 12,
        discussionCount: 8,
      },
      {
        id: 'course-2',
        title: 'Data Structures and Algorithms',
        code: 'CS201',
        instructorName: 'Dr. Sarah Martinez',
        studentCount: 38,
        assignmentCount: 10,
        discussionCount: 6,
      },
      {
        id: 'course-3',
        title: 'Web Development Fundamentals',
        code: 'CS301',
        instructorName: 'Dr. Sarah Martinez',
        studentCount: 32,
        assignmentCount: 8,
        discussionCount: 5,
      },
      {
        id: 'course-4',
        title: 'Database Systems',
        code: 'CS302',
        instructorName: 'Prof. James Wilson',
        studentCount: 35,
        assignmentCount: 9,
        discussionCount: 7,
      },
    ]);
    setLoading(false);
  }, []);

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

      {loading ? (
        <div className="loading-state">
          <div className="loading-spinner"></div>
          <p>Loading admin dashboard...</p>
        </div>
      ) : (
        <div className="dashboard-content">
          {/* Stats Cards */}
          <div className="stats-grid">
            <div className="stat-card">
              <div className="stat-value">{stats.totalUsers}</div>
              <div className="stat-label">Total Users</div>
              <div className="stat-trend positive">+12% this month</span>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalStudents}</div>
              <div className="stat-label">Students</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalLecturers}</div>
              <div className="stat-label">Lecturers</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalCourses}</div>
              <div className="stat-label">Courses</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalPrograms}</div>
              <div className="stat-label">Programs</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalDepartments}</div>
              <div className="stat-label">Departments</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalAssignments}</div>
              <div className="stat-label">Assignments</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{stats.totalDiscussions}</div>
              <div className="stat-label">Discussions</div>
            </div>
          </div>

          {/* Recent Activity */}
          <section className="dashboard-section">
            <div className="section-header">
              <h2>Recent Activity</h2>
              <a href="#" className="view-all">View all activity</span>
            </div>
            <div className="activity-list">
              {activities.map((activity) => (
                <div key={activity.id} className="activity-item">
                  <div className="activity-icon">
                    <span>{getActivityIcon(activity.type)}</span>
                  </div>
                  <div className="activity-info">
                    <span className="actor">{activity.author}</span>
                    <span className="action">{activity.title}</span>
                  </div>
                  <span className="time">{new Date(activity.timestamp).toLocaleDateString()}</span>
                </div>
              ))}
            </div>
          </section>

          {/* Recent Courses */}
          <section className="courses-section">
            <div className="section-header">
              <h2>Recent Courses</h2>
              <a href="/admin/courses" className="view-all">
                View all courses <span>→</span>
              </a>
            </div>
            <div className="courses-grid">
              {courses.map((course) => (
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
                    <Link href={`/admin/courses/${course.id}`} className="btn btn-sm btn-primary">
                      View
                    </button>
                    <button className="btn btn-sm btn-outline">Edit</button>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}
      </div>
    </div>
  );
}

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}