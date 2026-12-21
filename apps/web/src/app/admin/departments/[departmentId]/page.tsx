'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface Department {
  id: string;
  name: string;
  code: string;
  description: string;
  headOfDepartment: string;
  staffCount: number;
  courseCount: number;
  studentCount: number;
  createdAt: string;
}

interface DepartmentCourse {
  id: string;
  title: string;
  code: string;
  lecturerName: string;
  studentCount: number;
}

export default function DepartmentPage() {
  const [department, setDepartment] = useState<Department | null>(null);
  const [courses, setCourses] = useState<DepartmentCourse[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setDepartment({
      id: 'dept-1',
      name: 'Computer Science',
      code: 'CS',
      description: 'Department of Computer Science offering programs in computer science, software engineering, and information technology.',
      headOfDepartment: 'Dr. Sarah Martinez',
      studentCount: 150,
      courseCount: 12,
      studentCount: 230,
      createdAt: new Date(Date.now() - 86400000 * 365).toISOString(),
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
    <div className="department-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/admin/departments" className="back-btn">
              <span>←</span> Back to Departments
            </Link>
            <h1>{department?.name}</h1>
            <p>{department?.description}</p>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary">
              <span>✏</span> Edit Department
            </button>
            <button className="btn btn-danger">
              <span>🗑</span> Delete Department
            </button>
          </div>
        </div>
      </div>

      <div className="department-content">
        <div className="department-info">
          <div className="info-card">
            <h3>Department Information</h3>
            <div className="info-item">
              <span className="label">Department Code:</span>
              <span>{department?.code}</span>
            </div>
            <div className="info-item">
              <span className="label">Head of Department:</span>
              <span>{department?.headOfDepartment}</span>
            </div>
            <div className="info-item">
              <span className="label">Created:</span>
              <span>{new Date(department.createdAt).toLocaleDateString()}</span>
            </div>
          </div>

          <div className="stats-card">
            <h3>Department Statistics</h3>
            <div className="stat-row">
              <span className="stat-label">Total Students:</span>
              <span className="stat-value">{department.studentCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Total Courses:</span>
              <span>{department.courseCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Staff Count:</span>
              <span>{department.staffCount}</span>
            </div>
          </div>
        </div>

        <div className="courses-section">
          <h2>Department Courses</h2>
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