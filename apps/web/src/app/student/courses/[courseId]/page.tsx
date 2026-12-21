'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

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
  uploadedAt: Date;
}

interface Assignment {
  id: string;
  title: string;
  description: string;
  dueDate: Date;
  maxScore: number;
  status: 'not_started' | 'submitted' | 'graded';
  score?: number;
}

export default function CoursePage() {
  const [course, setCourse] = useState<Course | null>(null);
  const [materials, setMaterials] = useState<Material[]>([]);
  const [assignments, setAssignments] = useState<Assignment[]>([]);
  const [loading, setLoading] = useState(true);

  // Mock data - in production, these come from API
  const mockCourse: Course = {
    id: 'course-1',
    title: 'Introduction to Computer Science',
    code: 'CS101',
    instructorName: 'Dr. Sarah Martinez',
    instructorEmail: 'sarah.martinez@university.edu',
    studentCount: 45,
    assignmentCount: 12,
    discussionCount: 8,
    description: 'Introduction to computer science fundamentals including programming fundamentals, data structures, and algorithms.',
    createdAt: new Date(Date.now() - 86400000 * 30).toISOString(),
  };

  const mockMaterials: Material[] = [
    {
      id: 'mat-1',
      title: 'Week 1: Introduction to HTML',
      description: 'Lecture slides covering HTML basics and document structure',
      fileName: 'week1-html-basics.pdf',
      fileType: 'application/pdf',
      fileSize: 2457600,
      uploadedAt: new Date(Date.now() - 86400000 * 14),
    },
    {
      id: 'mat-2',
      title: 'Week 2: CSS Fundamentals',
      description: 'Video lecture covering CSS selectors, box model, and layout',
      fileName: 'week2-css-fundamentals.mp4',
      fileType: 'video/mp4',
      fileSize: 157286400,
      uploadedAt: new Date(Date.now() - 86400000 * 10),
    },
    {
      id: 'mat-3',
      title: 'Week 3: JavaScript Basics',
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
      </div>

      <div className="course-content">
        {/* Left Navigation */}
        <nav className="course-nav">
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
            <h3>Resources</h2>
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
                        {material.fileType === 'video/mp4' ? '🎥' : 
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
                ))}
              </div>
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
                        <span className="due-date">Due: {new Date(assignment.dueDate).toLocaleDateString()}</span>
                      </div>
                      <div className="assignment-status">
                        <span className={`status ${assignment.status}`}>{assignment.status}</span>
                        {assignment.score !== undefined && (
                          <span className="grade">Score: {assignment.score} / {assignment.maxScore}</span>
                        )}
                      </div>
                    </div>
                  ))}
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
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}