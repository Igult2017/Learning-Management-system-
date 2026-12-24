"use client";

import { useEffect, useState } from "react";
import Link from "next/link";

interface MyCourse {
  id: string;
  title: string;
  code: string;
  student_count: number;
  assignment_count: number;
}

export default function InstructorDashboard() {
  const [courses, setCourses] = useState<MyCourse[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setCourses([
      {
        id: "course-1",
        title: "Introduction to Computer Science",
        code: "CS101",
        student_count: 45,
        assignment_count: 12,
      },
      {
        id: "course-2",
        title: "Web Development Fundamentals",
        code: "WD201",
        student_count: 38,
        assignment_count: 8,
      },
      {
        id: "course-3",
        title: "Database Systems",
        code: "DB301",
        student_count: 32,
        assignment_count: 10,
      },
    ]);
    setLoading(false);
  }, []);

  return (
    <div className="instructor-dashboard">
      <div className="page-header">
        <h1>Instructor Dashboard</h1>
        <p>Manage your courses, lessons, and student attendance.</p>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <h3>Total Courses</h3>
          <span className="stat-value">{courses.length}</span>
        </div>
        <div className="stat-card">
          <h3>Total Students</h3>
          <span className="stat-value">
            {courses.reduce((sum, c) => sum + c.student_count, 0)}
          </span>
        </div>
        <div className="stat-card">
          <h3>Total Assignments</h3>
          <span className="stat-value">
            {courses.reduce((sum, c) => sum + c.assignment_count, 0)}
          </span>
        </div>
      </div>

      <div className="courses-section">
        <h2>My Courses</h2>
        <div className="courses-grid">
          {loading ? (
            <div className="loading">Loading courses...</div>
          ) : courses.length === 0 ? (
            <div className="empty-state">
              <p>No courses found.</p>
              <Link
                href="/instructor/courses/create"
                className="btn btn-primary"
              >
                Create Your First Course
              </Link>
            </div>
          ) : (
            courses.map((course) => (
              <div key={course.id} className="course-card">
                <div className="course-info">
                  <h3>{course.title}</h3>
                  <span className="course-code">{course.code}</span>
                </div>
                <div className="course-stats">
                  <span>👥 {course.student_count} students</span>
                  <span>📝 {course.assignment_count} assignments</span>
                </div>
                <div className="course-actions">
                  <Link
                    href={`/instructor/courses/${course.id}/lessons/create`}
                    className="btn btn-secondary"
                  >
                    Add Lesson
                  </Link>
                  <Link
                    href={`/instructor/courses/${course.id}/attendance`}
                    className="btn btn-secondary"
                  >
                    Attendance
                  </Link>
                </div>
              </div>
            ))
          )}
        </div>
      </div>

      <div className="quick-actions">
        <h2>Quick Actions</h2>
        <div className="actions-grid">
          <Link
            href="/instructor/courses/create"
            className="btn btn-primary btn-large"
          >
            <span>📚</span> Create New Course
          </Link>
          <Link
            href="/instructor/courses/create"
            className="btn btn-secondary btn-large"
          >
            <span>📖</span> Import Course Template
          </Link>
        </div>
      </div>
    </div>
  );
}
