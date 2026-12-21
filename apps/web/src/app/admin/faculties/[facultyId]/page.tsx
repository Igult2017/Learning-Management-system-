'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface Faculty {
  id: string;
  name: string;
  code: string;
  description: string;
  departments: string[];
  lecturerCount: number;
  courseCount: number;
  studentCount: number;
  createdAt: string;
}

export default function FacultyPage() {
  const [faculty, setFaculty] = useState<Faculty | null>(null);
  const [departments, setDepartments] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setFaculty({
      id: 'faculty-1',
      name: 'Faculty of Science and Technology',
      code: 'FST',
      description: 'Faculty of Science and Technology offering programs in computer science, engineering, and applied sciences.',
      departments: ['dept-1', 'dept-2'],
      lecturerCount: 35,
      courseCount: 25,
      studentCount: 250,
      createdAt: new Date(Date.now() - 86400000 * 365 * 3).toISOString(),
    });

    setDepartments([
      {
        id: 'dept-1',
        name: 'Computer Science',
        code: 'CS',
        studentCount: 150,
        courseCount: 12,
      },
      {
        id: 'dept-2',
        name: 'Information Technology',
        code: 'IT',
        studentCount: 100,
        courseCount: 10,
      },
    ]);
  }, []);

  return (
    <div className="faculty-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/admin/faculties" className="back-btn">
              <span>←</span> Back to Faculties
            </Link>
            <h1>{faculty.name}</h1>
            <p>{faculty.description}</p>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary">
              <span>✏</span> Edit Faculty
            </button>
            <button className="btn btn-danger">
              <span>🗑</span> Delete Faculty
            </button>
          </div>
        </div>
      </div>

      <div className="faculty-content">
        <div className="faculty-info">
          <div className="faculty-card">
            <h3>Faculty Information</h3>
            <div className="info-item">
              <span className="label">Faculty Code:</span>
              <span>{faculty.code}</span>
            </div>
            <div className="info-item">
              <span className="label">Created:</span>
              <span>{new Date(faculty.createdAt).toLocaleDateString()}</span>
            </div>
          </div>

          <div className="faculty-stats">
            <div className="stat-row">
              <span className="stat-label">Total Departments:</span>
              <span className="stat-value">{faculty.departments.length}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Total Lecturers:</span>
              <span className="stat-value">{faculty.lecturerCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Total Courses:</span>
              <span className="stat-value">{faculty.courseCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Total Students:</span>
              <span className="stat-value">{faculty.studentCount}</span>
            </div>
          </div>
        </div>

        <div className="departments-section">
          <h2>Departments</h2>
          <div className="departments-list">
            {departments.length === 0 ? (
              <div className="empty-state">
                <p>No departments found.</p>
              </div>
            ) : (
              departments.map((dept) => (
                <div key={dept.id} className="department-card">
                  <div className="department-info">
                    <h3>{dept.name}</h3>
                    <span className="department-code">{dept.code}</span>
                  </div>
                  <div className="department-stats">
                    <span className="student-count">{dept.studentCount} students</span>
                    <span className="course-count">{dept.courseCount} courses</span>
                  </div>
                  <div className="department-actions">
                    <button className="btn btn-primary">View Department</button>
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