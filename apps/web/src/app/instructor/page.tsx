"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { listInstructorCourses, InstructorCourse } from "@/lib/api";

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
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    const loadCourses = async () => {
      try {
        const res = await listInstructorCourses(1, 20);
        if (!cancelled) {
          setCourses(
            res.data.map((c) => ({
              id: c.id,
              title: c.title,
              code: c.code,
              student_count: c.studentCount,
              assignment_count: c.assignmentCount,
            })),
          );
          setError(null);
        }
      } catch (err: any) {
        if (!cancelled) {
          setError(err.message || "Failed to load courses");
        }
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    };

    loadCourses();

    return () => {
      cancelled = true;
    };
  }, []);

  if (loading) {
    return (
      <div className="instructor-dashboard">
        <div className="page-header">
          <h1>Instructor Dashboard</h1>
          <p>Manage your courses, lessons, and student attendance.</p>
        </div>
        <div className="loading">Loading courses...</div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="instructor-dashboard">
        <div className="page-header">
          <h1>Instructor Dashboard</h1>
          <p>Manage your courses, lessons, and student attendance.</p>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  const totalStudents = courses.reduce((sum, c) => sum + c.student_count, 0);
  const totalAssignments = courses.reduce(
    (sum, c) => sum + c.assignment_count,
    0,
  );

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
          <span className="stat-value">{totalStudents}</span>
        </div>
        <div className="stat-card">
          <h3>Total Assignments</h3>
          <span className="stat-value">{totalAssignments}</span>
        </div>
      </div>

      <div className="courses-section">
        <h2>My Courses</h2>
        <div className="courses-grid">
          {courses.length === 0 ? (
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
                  <Link
                    href={`/instructor/courses/${course.id}/question-banks`}
                    className="btn btn-secondary"
                  >
                    Question Bank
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
          <Link
            href="/instructor/question-banks"
            className="btn btn-secondary btn-large"
          >
            <span>🏦</span> Question Bank Library
          </Link>
          <Link
            href="/instructor/library"
            className="btn btn-secondary btn-large"
          >
            <span>📚</span> Question Library
          </Link>
          <Link
            href="/instructor/groups"
            className="btn btn-secondary btn-large"
          >
            <span>👥</span> Groups
          </Link>
          <Link
            href="/instructor/ai/providers"
            className="btn btn-secondary btn-large"
          >
            <span>🤖</span> AI Providers
          </Link>
          <Link
            href="/instructor/blogs"
            className="btn btn-secondary btn-large"
          >
            <span>📝</span> Blog Posts
          </Link>
          <Link
            href="/instructor/communication"
            className="btn btn-secondary btn-large"
          >
            <span>📤</span> Bulk Communication
          </Link>
        </div>
      </div>
    </div>
  );
}
