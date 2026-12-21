'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface CourseDetail {
  id: string;
  title: string;
  code: string;
  description: string;
  instructorName: string;
  instructorEmail: string;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
  createdAt: string;
}

interface AssignmentItem {
  id: string;
  title: string;
  status: 'draft' | 'published' | 'archived';
  dueDate: string;
  submissionCount: number;
  gradedCount: number;
}

export default function CoursePage() {
  const [course, setCourse] = useState<CourseDetail | null>(null);
  const [assignments, setAssignments] = useState<AssignmentItem[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    setCourse({
      id: 'course-1',
      title: 'Introduction to Computer Science',
      code: 'CS101',
      description: 'Introduction to computer science fundamentals including programming concepts, data structures, and algorithms.',
      instructorName: 'Dr. Sarah Martinez',
      studentCount: 45,
      assignmentCount: 12,
      discussionCount: 8,
      createdAt: new Date(Date.now() - 86400000 * 30).toISOString(),
    });

    setAssignments([
      {
        id: 'assignment-1',
        title: 'Weekly Assignment #1: Introduction to HTML',
        status: 'published',
        dueDate: new Date(Date.now() + 86400000 * 5).toISOString(),
        submissionCount: 42,
        gradedCount: 38,
      },
      {
        id: 'assignment-2',
        title: 'Weekly Assignment #2: CSS Styling',
        status: 'published',
        dueDate: new Date(Date.now() + 86400000 * 12).toISOString(),
        submissionCount: 38,
        gradedCount: 32,
      },
      {
        id: 'assignment-3',
        title: 'Weekly Assignment #3: JavaScript Basics',
        status: 'draft',
        dueDate: new Date(Date.now() + 86400000 * 19).toISOString(),
        submissionCount: 0,
        gradedCount: 0,
      },
    ]);
  }, []);

  return (
    <div className="course-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/admin/courses" className="back-btn">
              <span>←</span> Back to Courses
            </Link>
            <h1>{course?.title}</h1>
            <p>{course?.description}</p>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary">
              <span>✏</span> Edit Course
            </button>
            <button className="btn btn-danger">
              <span>🗑</span> Delete Course
            </button>
          </div>
        </div>
      </div>

      <div className="course-content">
        <div className="course-info">
          <div className="info-card">
            <h3>Course Information</h3>
            <div className="info-item">
              <span className="label">Course Code:</span>
              <span>{course?.code}</span>
            </div>
            <div className="info-item">
              <span className="label">Instructor:</span>
              <span>{course?.instructorName}</span>
            </div>
            <div className="info-item">
              <span className="label">Created:</span>
              <span>{new Date(course.createdAt).toLocaleDateString()}</span>
            </div>
          </div>

          <div className="stats-card">
            <h3>Course Statistics</h3>
            <div className="stat-row">
              <span className="stat-label">Total Students:</span>
              <span className="stat-value">{course.studentCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Total Assignments:</span>
              <span>{course.assignmentCount}</span>
            </div>
            <div className="stat-row">
              <span className="stat-label">Discussions:</span>
              <span>{course.discussionCount}</span>
            </div>
          </div>
        </div>

        <div className="assignments-section">
          <h2>Assignments</h2>
          <div className="assignments-list">
            {assignments.length === 0 ? (
              <div className="empty-state">
                <p>No assignments found.</p>
              </div>
            ) : (
              assignments.map((assignment) => (
                <div key={assignment.id} className="assignment-card">
                  <div className="assignment-info">
                    <h3>{assignment.title}</h3>
                    <span className={`status-badge ${assignment.status}`}>{assignment.status}</span>
                  </div>
                  <div className="assignment-details">
                    <span className="due-date">Due: {new Date(assignment.dueDate).toLocaleDateString()}</span>
                    <span className="submission-count">
                      {assignment.submissionCount} submissions, {assignment.gradedCount} graded
                    </span>
                  </div>
                  <div className="assignment-actions">
                    <button className="btn btn-primary">View Details</button>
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