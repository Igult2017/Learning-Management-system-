'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface Semester {
  id: string;
  name: string;
  code: string;
  startDate: Date;
  endDate: Date;
  isActive: boolean;
  courseCount: number;
  studentCount: number;
}

export default function SemesterPage() {
  const [semester, setSemester] = useState<Semester | null>(null);
  const [courses, setCourses] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setSemester({
      id: 'semester-1',
      name: 'Fall 2024',
      code: 'F2024',
      startDate: new Date(Date.now() - 86400000 * 30),
      endDate: new Date(Date.now() + 86400000 * 100),
      isActive: true,
      courseCount: 12,
      studentCount: 120,
    });

    setCourses([
      {
        id: 'course-1',
        title: 'Introduction to Computer Science',
        code: 'CS101',
        lecturerName: 'Dr. Sarah Martinez',
        studentCount: 45,
      },
      {
        id: 'course-2',
        title: 'Data Structures and Algorithms',
        code: 'CS201',
        lecturerName: 'Dr. Sarah Martinez',
        studentCount: 38,
      },
      {
        id: 'course-3',
        title: 'Web Development Fundamentals',
        code: 'CS301',
        lecturerName: 'Dr. Sarah Martinez',
        studentCount: 32,
      },
    ]);
  }, []);

  return (
    <div className="semester-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/admin/departments" className="back-btn">
              <span>←</span> Back to Departments
            </Link>
            <h1>{semester.name}</h1>
            <p>{semester.code}</p>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary">
              <span>✏</span> Edit Semester
            </button>
            <button className="btn btn-danger">
              <span>🗑</span> Delete Semester
            </button>
          </div>
        </div>
      </div>

      <div className="semester-content">
        <div className="semester-info">
          <div className="semester-card">
            <h3>Semester Information</h3>
            <div className="info-item">
              <span className="label">Semester Code:</span>
              <span>{semester.code}</span>
            </div>
            <div className="info-item">
              <span className="label">Start Date:</span>
              <span>{new Date(semester.startDate).toLocaleDateString()}</span>
            </div>
            <div className="info-item">
              <span className="label">End Date:</span>
              <span>{new Date(semester.endDate).toLocaleDateString()}</span>
            </div>
            <div className="info-item">
              <span className="label">Status:</span>
              <span className={`status-badge ${semester.isActive ? 'active' : 'inactive'}`}>
                {semester.isActive ? 'Active' : 'Inactive'}
              </span>
            </div>
          </div>

          <div className="semester-stats">
            <div className="stat-card">
              <div className="stat-value">{courses.length}</div>
              <div className="stat-label">Total Courses</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{semester.studentCount}</div>
              <div className="stat-label">Total Students</div>
            </div>
          </div>
        </div>

        <div className="courses-section">
          <h2>Semester Courses</h2>
          <div className="courses-list">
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
                  <div className="course-details">
                    <span className="instructor">{course.lecturerName}</span>
                    <span className="student-count">{course.studentCount} students</span>
                  </div>
                  <div className="course-actions">
                    <button className="btn btn-primary">View Course</button>
                    <button className="btn btn-secondary">Edit</button>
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

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}