'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface Program {
  id: string;
  name: string;
  code: string;
  description: string;
  departmentId: string;
  departmentName: string;
  studentCount: number;
  courseCount: number;
  createdAt: string;
}

interface ProgramCourse {
  id: string;
  title: string;
  code: string;
  lecturerName: string;
  studentCount: number;
}

export default function ProgramPage() {
  const [program, setProgram] = useState<Program | null>(null);
  const [courses, setCourses] = useState<ProgramCourse[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setProgram({
      id: 'program-1',
      name: 'Bachelor of Science in Computer Science',
      code: 'BSCS',
      description: 'Bachelor of Science in Computer Science program covering fundamentals of computer science, programming, algorithms, and software engineering.',
      departmentId: 'dept-1',
      departmentName: 'Computer Science',
      studentCount: 150,
      courseCount: 40,
      createdAt: new Date(Date.now() - 86400000 * 365 * 2).toISOString(),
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
        title: 'Computer Architecture',
        code: 'CS302',
        lecturerName: 'Prof. James Wilson',
        studentCount: 35,
      },
    ]);
  }, []);

  return (
    <div className="program-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/admin/programs" className="back-btn">
              <span>←</span> Back to Programs
            </Link>
            <h1>{program?.name}</h1>
            <p>{program?.description}</p>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary">
              <span>✏</span> Edit Program
            </button>
            <button className="btn btn-danger">
              <span>🗑</span> Delete Program
            </button>
          </div>
        </div>
      </div>

      <div className="program-content">
        <div className="program-info">
          <div className="info-card">
            <h3>Program Information</h3>
            <div className="info-item">
              <span className="label">Program Code:</span>
              <span>{program?.code}</span>
            </div>
            <div className="info-item">
              <span className="label">Department:</span>
              <span>{program?.departmentName}</span>
            </div>
            <div className="info-item">
              <span className="label">Created:</span>
              <span>{new Date(program.createdAt).toLocaleDateString()}</span>
            </div>
          </div>

          <div className="stats-card">
            <h3>Program Statistics</h3>
            <div className="stat-row">
              <span className="stat-label">Total Students:</span>
              <span className="stat-value">{program.studentCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Total Courses:</span>
              <span>{program.courseCount}</span>
            </div>
          </div>
        </div>

        <div className="courses-section">
          <h2>Program Courses</h2>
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