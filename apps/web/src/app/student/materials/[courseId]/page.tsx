'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface CourseMaterial {
  id: string;
  title: string;
  description: string;
  fileName: string;
  fileType: string;
  fileSize: number;
  uploadedAt: string;
}

interface Course {
  id: string;
  title: string;
  code: string;
  instructorName: string;
}

export default function CourseMaterialsPage() {
  const [course, setCourse] = useState<Course | null>(null);
  const [materials, setMaterials] = useState<Material[]>([]);
  const [loading, setLoading] = useState(true);

  // Mock data - in production, these come from API
  const mockCourse: Course = {
    id: 'course-1',
    title: 'Introduction to Computer Science',
    code: 'CS101',
    instructorName: 'Dr. Sarah Martinez',
    studentCount: 45,
    assignmentCount: 12,
    discussionCount: 8,
    description: 'Introduction to computer science fundamentals including programming concepts, data structures, and algorithms.',
    createdAt: new Date(Date.now() - 86400000 * 30).toISOString(),
  };

  const mockMaterials: Material[] = [
    {
      id: 'mat-1',
      title: 'Week 1: Introduction to HTML',
      description: 'Lecture slides covering HTML basics, document structure, and semantic elements',
      fileName: 'week1-html-basics.pdf',
      fileType: 'application/pdf',
      fileSize: 2457600,
      uploadedAt: new Date(Date.now() - 86400000 * 14).toISOString(),
    },
    {
      id: 'mat-2',
      title: 'Week 2: CSS Fundamentals',
      description: 'Video lecture covering CSS selectors, box model, layout, and responsive design',
      fileName: 'week2-css-fundamentals.mp4',
      fileType: 'video/mp4',
      fileSize: 157286400,
      uploadedAt: new Date(Date.now() - 86400000 * 10).toISOString(),
    },
    {
      id: 'mat-3',
      title: 'Week 3: JavaScript Basics',
      description: 'Reading material covering JavaScript variables, functions, control flow, and DOM manipulation',
      fileName: 'week3-js-basics.pdf',
      fileType: 'application/pdf',
      fileSize: 1048576,
      uploadedAt: new Date(Date.now() - 86400000 * 7).toISOString(),
    },
    {
      id: 'mat-4',
      title: 'Week 4: JavaScript DOM Manipulation',
      description: 'Code examples and practice files for DOM manipulation and event handling',
      fileName: 'week4-dom-examples.zip',
      fileType: 'application/zip',
      fileSize: 2097152,
      uploadedAt: new Date(Date.now() - 86400000 * 4).toISOString(),
    },
  ];

  useEffect(() => {
    setCourse(mockCourse);
    setMaterials(mockMaterials);
    setLoading(false);
  }, []);

  const formatFileSize = (bytes: number) => {
    if (bytes === 0) return '0 Bytes';
    const k = 1024;
    const dm = Math.floor(Math.log(bytes) / Math.log(k));
    const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
    return parseFloat((bytes / Math.pow(k, dm)).toFixed(2)) + ' ' + sizes[dm];
  };

  const formatDate = (dateString: string) => {
    const d = new Date(dateString);
    return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
  }

  return (
    <div className="course-materials-page">
      <div className="page-header">
        <div className="header-content">
          <div className="course-info">
            <Link href="/student/courses" className="back-btn">
              <span>←</span> My Courses
            </Link>
            <h1>{course?.title}</h1>
            <p>{course.code}</p>
          </div>
          <div className="course-actions">
            <button className="btn btn-primary" onClick={() => setShowCreateThread(true)}>
              <span>⬇</span> Download All
            </button>
          </div>
        </div>
      </div>

      <div className="course-content">
        <div className="course-info-card">
          <h2>{course.title}</h3>
          <p>{course.description}</p>
          <div className="course-meta">
            <span><strong>Instructor:</strong> {course.instructorName}</span>
            <span><strong>Code:</strong> {course.code}</span>
            <span><strong>Materials:</strong> {materials.length} items</span>
          </div>
        </div>

        <div className="materials-list">
          <h3>Course Materials ({materials.length})</h3>
          
          {materials.length === 0 ? (
            <div className="empty-state">
              <p>No course materials available yet.</p>
            </div>
          ) : (
            materials.map((material) => (
              <div key={material.id} className="material-card">
                <div className="material-info">
                  <div className="material-icon">
                    {material.fileType.startsWith('video') ? '🎥' : 
                     material.fileType.includes('pdf') ? '📄' :
                     material.fileType.startsWith('image/') ? '🖼️' : '📄'}
                    </div>
                    <div className="material-details">
                      <h4>{material.title}</h4>
                      <p>{material.description}</p>
                      <span className="file-info">
                        {material.fileName} • {formatFileSize(material.fileSize)}
                      </span>
                    </div>
                    <div className="material-actions">
                      <a href={material.filePath} download className="btn btn-primary">
                        ⬇ Download
                      </a>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

function formatFileSize(bytes: number): string {
  if (bytes === 0) return '0 Bytes';
  const k = 1024;
  const dm = Math.floor(Math.log(bytes) / Math.log(k));
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
  return parseFloat((bytes / Math.pow(k, dm)).toFixed(2)) + ' ' + sizes[dm];
}

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}