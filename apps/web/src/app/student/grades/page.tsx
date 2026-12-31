'use client';

import { useEffect, useState } from 'react';
import { listStudentGrades, StudentGrade } from '@/lib/api';

interface GradeItem {
  id: string;
  courseName: string;
  courseCode: string;
  assignmentTitle?: string;
  examinationTitle?: string;
  quizTitle?: string;
  letterGrade: string;
  score: number;
  maxScore: number;
  gradedAt?: string;
  feedback?: string;
}

export default function GradesPage() {
  const [grades, setGrades] = useState<GradeItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadGrades();
  }, []);

  const loadGrades = async () => {
    try {
      const res = await listStudentGrades(1, 50);
      setGrades(res.data);
    } catch (err: any) {
      console.error('Failed to load grades:', err);
    } finally {
      setLoading(false);
    }
  };

  const getGradeColor = (grade: string) => {
    switch (grade.charAt(0)) {
      case 'A': return 'grade-a';
      case 'B': return 'grade-b';
      case 'C': return 'grade-c';
      case 'D': return 'grade-d';
      default: return 'grade-f';
    }
  };

  const calculateAverage = () => {
    if (grades.length === 0) return 0;
    const total = grades.reduce((sum, g) => sum + g.score, 0);
    const max = grades.reduce((sum, g) => sum + g.maxScore, 0);
    return Math.round((total / max) * 100);
  };

  if (loading) {
    return (
      <div className="grades-page">
        <div className="dashboard-header">
          <div className="header-content">
            <div className="user-info">
              <h1>My Grades</h1>
              <p>View your grades across all courses.</p>
            </div>
          </div>
        </div>
        <div className="loading">Loading grades...</div>
      </div>
    );
  }

  const calculateAverage = () => {
    if (grades.length === 0) return 0;
    const total = grades.reduce((sum, g) => sum + g.score, 0);
    const max = grades.reduce((sum, g) => sum + g.maxScore, 0);
    return Math.round((total / max) * 100);
  };

  return (
    <div className="grades-page">
      <div className="dashboard-header">
        <div className="header-content">
          <div className="user-info">
            <h1>My Grades</h1>
            <p>View your grades across all courses.</p>
          </div>
          <div className="grade-summary">
            <div className="summary-card">
              <h3>{calculateAverage()}%</h3>
              <p>Overall Grade</p>
            </div>
            <div className="summary-card">
              <h3>{grades.length}</h3>
              <p>Assignments Graded</p>
            </div>
            <div className="summary-card">
              <h3>{grades.filter(g => g.letterGrade.charAt(0) === 'A').length}</h3>
              <p>A Grades</p>
            </div>
          </div>
        </div>
      </div>

      <div className="grades-content">
        <section className="grades-section">
          <div className="grades-list">
            {grades.length === 0 ? (
              <div className="empty-state">
                <p>No grades yet.</p>
              </div>
            ) : (
              grades.map((g) => (
                <div key={g.id} className="grade-card">
                  <div className="grade-info">
                    <h3>{g.courseName}</h3>
                    <p>{g.assignmentTitle || g.examinationTitle || g.quizTitle || 'Assignment'}</p>
                    <p>{g.courseCode}</p>
                  </div>
                  <div className="grade-detail">
                    <span className={`grade-badge ${getGradeColor(g.letterGrade)}`}>
                      {g.letterGrade}
                    </span>
                    <div className="score-info">
                      <span>{g.score} / {g.maxScore}</span>
                      <span>(${Math.round((g.score / g.maxScore) * 100)}%)</span>
                    </div>
                  </div>
                  <div className="grade-footer">
                    <small>Graded: {g.gradedAt ? new Date(g.gradedAt).toLocaleDateString() : 'N/A'}</small>
                    {g.feedback && <span className="feedback-badge">💬 Feedback</span>}
                  </div>
                </div>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
}

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}

function getGradeColor(grade: string): string {
  switch (grade.charAt(0)) {
    case 'A': return 'grade-a';
    case 'B': return 'grade-b';
    case 'C': return 'grade-c';
    case 'D': return 'grade-d';
    default: return 'grade-f';
  }
}