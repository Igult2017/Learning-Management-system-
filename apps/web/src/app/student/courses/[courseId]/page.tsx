'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { useParams } from 'next/navigation';
import { getStudentCourse, listStudentMaterials, listStudentAssignments, StudentCourse, StudentMaterial, StudentAssignment } from '@/lib/api';

interface Course {
  id: string;
  title: string;
  code: string;
  instructorName: string;
  instructorEmail: string;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
  description: string;
  createdAt: string;
}

interface Material {
  id: string;
  title: string;
  description: string;
  fileName: string;
  fileType: string;
  fileSize: number;
  uploadedAt: string;
}

interface Assignment {
  id: string;
  title: string;
  description?: string;
  dueDate?: string;
  maxScore: number;
  status: string;
  score?: number;
}

export default function CoursePage() {
  const params = useParams();
  const courseId = params.courseId as string;
  const [course, setCourse] = useState<Course | null>(null);
  const [materials, setMaterials] = useState<Material[]>([]);
  const [assignments, setAssignments] = useState<Assignment[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadData();
  }, [courseId]);

  const loadData = async () => {
    try {
      const [courseRes, materialsRes, assignmentsRes] = await Promise.all([
        getStudentCourse(courseId),
        listStudentMaterials(courseId, 1, 50),
        listStudentAssignments(courseId, 1, 50),
      ]);
      setCourse(courseRes.data);
      setMaterials(materialsRes.data);
      setAssignments(assignmentsRes.data);
    } catch (err: any) {
      console.error('Failed to load course data:', err);
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="course-page">
        <div className="loading">Loading course...</div>
      </div>
    );
  }

  if (!course) {
    return (
      <div className="course-page">
        <div className="empty-state">
          <p>Course not found.</p>
          <Link href="/student/courses" className="btn btn-primary">Back to Courses</Link>
        </div>
      </div>
    );
  }
      description: 'Reading material covering JavaScript variables, functions, and control flow',
      fileName: 'week3-js-basics.pdf',
      fileType: 'application/pdf',
      fileSize: 1048576,
      uploadedAt: new Date(Date.now() - 86400000 * 7),
    },
  ];

  const mockAssignments: Assignment[] = [
    {
      id: 'assign-1',
      title: 'Week 1: HTML Basics',
      description: 'Create a simple HTML webpage demonstrating basic structure and semantic elements',
      dueDate: new Date(Date.now() + 86400000 * 5),
      maxScore: 100,
      status: 'submitted',
      score: 92,
    },
    {
      id: 'assign-2',
      title: 'Week 2: CSS Styling',
      description: 'Apply CSS styling to your HTML page with colors, fonts, and layout',
      dueDate: new Date(Date.now() + 86400000 * 12),
      maxScore: 100,
      status: 'submitted',
      score: 85,
    },
    {
      id: 'assign-3',
      title: 'Week 3: JavaScript Variables',
      description: 'Implement JavaScript variables, functions, and conditional logic',
      dueDate: new Date(Date.now() + 86400000 * 19),
      maxScore: 100,
      status: 'pending',
    },
  ];

  useEffect(() => {
    setCourse(mockCourse);
    setMaterials(mockMaterials);
    setAssignments(mockAssignments);
    setLoading(false);
  }, []);

  return (
    <div className="course-page">
      <nav className="course-nav">
        <Link href="/student/dashboard" className="back-btn">
          ← Back to Dashboard
        </Link>
        <h1>{course.title}</h1>
        <div className="course-meta">
          <span>{course.code}</span>
          <span>Instructor: {course.instructorName}</span>
          <span>{course.studentCount} students</span>
        </div>
      </nav>

      <div className="course-content">
        {/* Left Navigation */}
        <nav className="course-sidebar">
          <div className="nav-section">
            <h3>Course Content</h3>
            <div className="nav-item active">
              <span>📄</span> Materials
            </div>
            <div className="nav-item">
              <span>📝</span> Assignments
            </div>
          </div>

          <div className="nav-section">
            <h3>Resources</h3>
            <div className="nav-item">
              <span>📧</span> Contact Instructor
            </div>
            <div className="nav-item">
              <span>📊</span> View Grades
            </div>
          </div>
        </nav>

        <div className="course-content-main">
          <div className="materials-section">
            <div className="section-header">
              <h2>Course Materials</h2>
              <span className="material-count">{materials.length} items</span>
            </div>

            <div className="materials-list">
              {materials.length === 0 ? (
                <div className="empty-state">
                  <p>No materials available yet.</p>
                </div>
              ) : (
                materials.map((material) => (
                  <div key={material.id} className="material-card">
                    <div className="material-info">
                      <div className="material-type">
                        {material.file_type === 'video/mp4' ? '🎥' :
                         material.file_type === 'application/pdf' ? '📄' :
                         material.file_type === 'application/zip' ? '📦' : '📄'}
                      </div>
                      <div className="material-details">
                        <h4>{material.title}</h4>
                        <p>{material.description}</p>
                        <span className="file-info">
                          {material.file_name} • {Math.round(material.file_size / 1024 / 1024)} MB
                        </span>
                      </div>
                      <div className="material-actions">
                        <button className="btn btn-primary">
                          Download
                        </button>
                      </div>
                    </div>
                  </div>
                ))
              )}
            </div>

            <div className="assignments-section">
              <h3>Assignments</h3>
              <div className="assignments-list">
                {assignments.length === 0 ? (
                  <div className="empty-state">
                    <p>No assignments yet.</p>
                  </div>
                ) : (
                  assignments.map((assignment) => (
                    <div key={assignment.id} className="assignment-card">
                      <div className="assignment-info">
                        <h4>{assignment.title}</h4>
                        <p>{assignment.description}</p>
                        <span className="due-date">Due: {assignment.due_date ? new Date(assignment.due_date).toLocaleDateString() : 'N/A'}</span>
                      </div>
                      <div className="assignment-status">
                        <span className={`status ${assignment.status}`}>{assignment.status}</span>
                        {assignment.score !== undefined && (
                          <span className="grade">Score: {assignment.score} / {assignment.max_score}</span>
                        )}
                      </div>
                    </div>
                  ))
                )}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

function formatDate(date: Date) {
  const d = new Date(date);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}