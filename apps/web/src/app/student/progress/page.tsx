'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { useParams } from 'next/navigation';
import { getStudentProgress, listStudentCourses, StudentProgress, StudentCourse } from '@/lib/api';

interface CourseProgress {
  course: StudentCourse;
  progress: StudentProgress | null;
}

export default function StudentProgressPage() {
  const params = useParams();
  const courseId = params.courseId as string | undefined;
  const [courses, setCourses] = useState<StudentCourse[]>([]);
  const [courseProgress, setCourseProgress] = useState<CourseProgress[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedCourse, setSelectedCourse] = useState<string | null>(courseId || null);
  const [progress, setProgress] = useState<StudentProgress | null>(null);

  useEffect(() => {
    loadCourses();
  }, []);

  useEffect(() => {
    if (selectedCourse) {
      loadProgress();
    }
  }, [selectedCourse]);

  const loadCourses = async () => {
    try {
      const res = await listStudentCourses(1, 50);
      setCourses(res.data);
      if (!selectedCourse && res.data.length > 0) {
        setSelectedCourse(res.data[0].id);
      }
    } catch (err: any) {
      console.error('Failed to load courses:', err);
    }
  };

  const loadProgress = async () => {
    if (!selectedCourse) return;
    try {
      const res = await getStudentProgress(selectedCourse);
      setProgress(res.data);
    } catch (err: any) {
      console.error('Failed to load progress:', err);
    }
  };

  const handleCourseChange = (courseId: string) => {
    setSelectedCourse(courseId);
  };

  if (loading) {
    return (
      <div className="progress-page">
        <div className="page-header">
          <h1>Course Progress</h1>
          <p>Track your learning progress across all courses</p>
        </div>
        <div className="loading">Loading...</div>
      </div>
    );
  }

  return (
    <div className="progress-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Course Progress</h1>
          <p>Track your learning progress across all courses</p>
        </div>
        <div className="header-actions">
          <select
            value={selectedCourse || ''}
            onChange={(e) => handleCourseChange(e.target.value)}
            className="form-select"
          >
            <option value="">Select a course...</option>
            {courses.map((course) => (
              <option key={course.id} value={course.id}>
                {course.title} ({course.code})
              </option>
            ))}
          </select>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      {selectedCourse && (
        <div className="progress-content">
          <div className="progress-header">
            <div className="progress-overview">
              <div className="progress-ring">
                <svg width="120" height="120" viewBox="0 0 120 120">
                  <circle
                    cx="60"
                    cy="60"
                    r="54"
                    stroke="#e0e0e0"
                    strokeWidth="12"
                    fill="none"
                  />
                  <circle
                    cx="60"
                    cy="60"
                    r="54"
                    stroke={progress?.completion_percentage ? (progress.completion_percentage > 70 ? '#4caf50' : progress.completion_percentage > 40 ? '#ff9800' : '#f44336') : '#e0e0e0'}
                    strokeWidth="12"
                    fill="none"
                    strokeDasharray={339.29}
                    strokeDashoffset={339.29 - (progress?.completion_percentage || 0) / 100 * 339.29}
                    strokeLinecap="round"
                    transform="rotate(-90 60 60)"
                    style={{ transition: 'stroke-dashoffset 0.5s ease' }}
                  />
                  <text
                    x="60"
                    y="68"
                    textAnchor="middle"
                    fontSize="24"
                    fontWeight="bold"
                    fill="#333"
                  >
                    {progress?.completion_percentage ? Math.round(progress.completion_percentage) : 0}%
                  </text>
                </svg>
              </div>
              <div className="progress-stats">
                <h2>{progress?.course_id && courses.find(c => c.id === progress.course_id)?.title}</h2>
                <div className="stats-grid">
                  <div className="stat">
                    <span className="stat-value">{progress?.completed_modules || 0}</span>
                    <span className="stat-label">Modules Completed</span>
                  </div>
                  <div className="stat">
                    <span className="stat-value">{progress?.completed_lessons || 0}</span>
                    <span className="stat-label">Lessons Completed</span>
                  </div>
                  <div className="stat">
                    <span className="stat-value">{progress?.completed_assignments || 0}</span>
                    <span className="stat-label">Assignments Completed</span>
                  </div>
                  <div className="stat">
                    <span className="stat-value">{progress?.average_score ? Math.round(progress.average_score) : 0}%</span>
                    <span className="stat-label">Average Score</span>
                  </div>
                </div>
              </div>
            </div>

            <div className="progress-details">
              <section className="progress-section">
                <h3>Module Progress</h3>
                <div className="progress-bars">
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Module 1: Introduction to HTML</span>
                      <span>100%</span>
                    </div>
                    <div className="progress-bar">
                      <div className="bar-fill" style={{ width: '100%' }}></div>
                    </div>
                  </div>
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Module 2: CSS Fundamentals</span>
                      <span>80%</span>
                    </div>
                    <div className="progress-bar">
                      <div className="bar-fill" style={{ width: '80%' }}></div>
                    </div>
                  </div>
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Module 3: JavaScript Basics</span>
                      <span>60%</span>
                    </div>
                    <div className="progress-bar">
                      <div className="bar-fill" style={{ width: '60%' }}></div>
                    </div>
                  </div>
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Module 4: React Fundamentals</span>
                      <span>0%</span>
                    </div>
                    <div className="progress-bar">
                      <div className="bar-fill" style={{ width: '0%' }}></div>
                    </div>
                  </div>
                </div>
              </section>

              <section className="progress-section">
                <h3>Assignment Progress</h3>
                <div className="progress-bars">
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Assignment 1: HTML Basics</span>
                      <span>Completed</span>
                    </div>
                    <div className="progress-bar completed">
                      <div className="bar-fill" style={{ width: '100%' }}></div>
                    </div>
                  </div>
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Assignment 2: CSS Styling</span>
                      <span>Submitted</span>
                    </div>
                    <div className="progress-bar submitted">
                      <div className="bar-fill" style={{ width: '100%' }}></div>
                    </div>
                  </div>
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Assignment 3: JavaScript Variables</span>
                      <span>In Progress</span>
                    </div>
                    <div className="progress-bar in-progress">
                      <div className="bar-fill" style={{ width: '50%' }}></div>
                    </div>
                  </div>
                  <div className="progress-bar-item">
                    <div className="bar-header">
                      <span>Assignment 4: React Components</span>
                      <span>Not Started</span>
                    </div>
                    <div className="progress-bar not-started">
                      <div className="bar-fill" style={{ width: '0%' }}></div>
                    </div>
                  </div>
                </div>
              </section>

              <section className="progress-section">
                <h3>Upcoming Deadlines</h3>
                <div className="deadlines-list">
                  <div className="deadline-card">
                    <div className="deadline-info">
                      <h4>Assignment 3: JavaScript Variables</h4>
                      <p>CS101 - Introduction to Computer Science</p>
                    </div>
                    <div className="deadline-status">
                      <span className="status-badge badge-warning">Due in 3 days</span>
                      <span className="deadline-date">Due: Jan 15, 2025</span>
                    </div>
                  </div>
                  <div className="deadline-card">
                    <div className="deadline-info">
                      <h4>Quiz 4: React Components</h4>
                      <p>CS101 - Introduction to Computer Science</p>
                    </div>
                    <div className="deadline-status">
                      <span className="status-badge badge-info">Due in 7 days</span>
                      <span className="deadline-date">Due: Jan 19, 2025</span>
                    </div>
                  </div>
                </div>
              </section>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function handleCourseChange(courseId: string) {
  // This will be handled by the component's state
}