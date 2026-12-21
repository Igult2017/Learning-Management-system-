'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface UserDetail {
  id: string;
  name: string;
  email: string;
  role: 'student' | 'lecturer' | 'admin';
  department: string;
  program: string;
  courses: string[];
  joinDate: string;
  status: 'active' | 'inactive' | 'suspended';
}

interface UserStat {
  label: string;
  value: string | number;
  trend?: string;
}

export default function UserDetailPage() {
  const [user, setUser] = useState<any>(null);
  const [courses, setCourses] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setUser({
      id: 'user-1',
      name: 'Alice Johnson',
      email: 'alice.johnson@university.edu',
      role: 'student',
      department: 'Computer Science',
      program: 'Computer Science',
      courses: ['CS101', 'CS201', 'CS301'],
      joinDate: new Date(Date.now() - 86400000 * 180).toISOString(),
      status: 'active',
    });

    setCourses([
      { id: 'course-1', title: 'Introduction to Computer Science', code: 'CS101', progress: 75 },
      { id: 'course-2', title: 'Data Structures and Algorithms', code: 'CS201', progress: 45 },
      { id: 'course-3', title: 'Web Development Fundamentals', code: 'CS301', progress: 20 },
    ]);
    setLoading(false);
  }, []);

  return (
    <div className="user-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/admin/users" className="back-btn">
              <span>←</span> Back to Users
            </Link>
            <h1>{user?.name}</h1>
            <p>{user?.email}</p>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary">
              <span>✏</span> Edit User
            </button>
            <button className="btn btn-danger">
              <span>🗑</span> Delete User
            </button>
          </div>
        </div>
      </div>

      <div className="user-content">
        <div className="user-profile-card">
          <div className="profile-header">
            <div className="profile-avatar">
              <span className="avatar-letter">{user.name.charAt(0)}</span>
            </div>
            <div className="profile-info">
              <h2>{user.name}</h3>
              <p className="email">{user.email}</p>
              <span className={`role-badge ${user.role}`}>{user.role}</span>
              <span className={`status-badge ${user.status}`}>{user.status}</span>
            </div>
          </div>
          <div className="profile-details">
            <div className="detail-item">
              <label>Department</label>
              <span>{user.department}</span>
            </div>
            <div className="detail-item">
              <label>Program</label>
              <span>{user.program}</span>
            </div>
            <div className="detail-item">
              <label>Joined</label>
              <span>{new Date(user.joinDate).toLocaleDateString()}</span>
            </div>
          </div>
        </div>

        <div className="enrolled-courses">
          <h3>Enrolled Courses ({courses.length})</h3>
          <div className="courses-list">
            {courses.length === 0 ? (
              <div className="empty-state">
                <p>No courses enrolled.</p>
              </div>
            ) : (
              courses.map((course) => (
                <div key={course.id} className="course-item">
                  <div className="course-info">
                    <h5>{course.title}</h5>
                    <p>{course.code}</p>
                  </div>
                  <div className="course-progress">
                    <div className="progress-bar">
                      <div className="progress-fill" style={{ width: `${course.progress}%` }}></div>
                    </div>
                    <span className="progress-text">{course.progress}%</span>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}