'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface CourseOverview {
  id: string;
  title: string;
  code: string;
  instructorName: string;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
}

interface DeadlineItem {
  id: string;
  title: string;
  courseName: string;
  courseCode: string;
  type: string;
  dueDate: string;
  status: 'pending' | 'submitted' | 'graded' | 'overdue';
}

interface GradeItem {
  id: string;
  courseName: string;
  courseCode: string;
  assignmentTitle: string;
  grade: string;
  score: number;
  maxScore: number;
  gradedAt: string;
}

export default function StudentDashboardPage() {
  const [courses, setCourses] = useState<CourseOverviewType[]>([]);
  const [deadlines, setDeadlines] = useState<DeadlineItem[]>([]);
  const [grades, setGrades] = useState<GradeItem[]>([]);
  const [loading, setLoading] = useState(true);

  // Mock data - in production, these come from API
  const mockCourses: CourseOverviewType[] = [
    {
      id: 'course-1',
      title: 'Introduction to Computer Science',
      code: 'CS101',
      instructorName: 'Dr. Sarah Martinez',
      studentCount: 45,
      assignmentCount: 12,
      discussionCount: 8,
    },
    {
      id: 'course-2',
      title: 'Data Structures and Algorithms',
      code: 'CS201',
      instructorName: 'Dr. Sarah Martinez',
      studentCount: 38,
      assignmentCount: 10,
      discussionCount: 6,
    },
    {
      id: 'course-3',
      title: 'Web Development Fundamentals',
      code: 'CS301',
      instructorName: 'Dr. Sarah Martinez',
      studentCount: 32,
      assignmentCount: 8,
      discussionCount: 5,
    },
  ];

  const mockDeadlines: DeadlineItem[] = [
    {
      id: 'd-1',
      title: 'Weekly Assignment #1: Introduction to HTML',
      courseName: 'Introduction to Computer Science',
      courseCode: 'CS101',
      type: 'Assignment',
      dueDate: new Date(Date.now() + 86400000 * 2).toISOString(),
      status: 'submitted',
    },
    {
      id: 'd-2',
      title: 'Quiz 3: Functions and Loops',
      courseName: 'Introduction to Computer Science',
      courseCode: 'CS101',
      type: 'Quiz',
      dueDate: new Date(Date.now() + 86400000 * 1).toISOString(),
      status: 'pending',
    },
    {
      id: 'd-3',
      title: 'Midterm Examination',
      courseName: 'Data Structures and Algorithms',
      courseCode: 'CS201',
      type: 'Examination',
      dueDate: new Date(Date.now() + 86400000 * 14).toISOString(),
      status: 'pending',
    },
    {
      id: 'd-4',
      title: 'Assignment 2: CSS Styling',
      courseName: 'Web Development Fundamentals',
      courseCode: 'CS301',
      type: 'Assignment',
      dueDate: new Date(Date.now() - 86400000).toISOString(),
      status: 'graded',
    },
  ];

  const mockGrades: GradeItem[] = [
    {
      id: 'g-1',
      courseName: 'Introduction to Computer Science',
      courseCode: 'CS101',
      assignmentTitle: 'Assignment 1: Hello World',
      grade: 'B+',
      score: 87,
      maxScore: 100,
      gradedAt: new Date(Date.now() - 86400000 * 3).toISOString(),
    },
    {
      id: 'g-2',
      courseName: 'Introduction to Computer Science',
      courseCode: 'CS101',
      assignmentTitle: 'Quiz 1: Basic Syntax',
      grade: 'A',
      score: 94,
      maxScore: 100,
      gradedAt: new Date(Date.now() - 86400000 * 5).toISOString(),
    },
    {
      id: 'g-3',
      courseName: 'Web Development Fundamentals',
      courseCode: 'CS301',
      assignmentTitle: 'Assignment 2: CSS Styling',
      grade: 'B-',
      score: 78,
      maxScore: 100,
      gradedAt: new Date(Date.now() - 86400000 * 1).toISOString(),
    },
  ];

  useEffect(() => {
    setCourses(mockCourses);
    setDeadlines(mockDeadlines);
    setGrades(mockGrades);
    setLoading(false);
  }, []);

  const upcomingDeadlines = deadlines.filter(d => new Date(d.dueDate) > new Date()).slice(0, 5);
  const overdueDeadlines = deadlines.filter(d => new Date(d.dueDate) < new Date() && d.status !== 'graded');

  return (
    <div className="student-dashboard">
      <div className="dashboard-header">
        <div className="header-content">
          <div className="user-info">
            <div className="avatar">
              <img src="/api/users/student-1/avatar" alt="Student avatar" />
            </div>
            <div className="user-info-text">
              <h1>Alex Johnson</h1>
              <p>Student - College of Computer Science</p>
            </div>
            <div className="profile-actions">
              <button className="btn btn-secondary">Edit Profile</button>
            </div>
          </div>
        </div>
        
        <div className="main-nav">
          <button className="nav-btn active">
            <span>📊</span> Dashboard
          </button>
          <button className="nav-btn">
            <span>📚</span> My Courses
          </button>
          <button className="nav-btn">
            <span>📝</span> Assignments
          </button>
          <button className="nav-btn">
            <span>💬</span> Discussions
          </button>
          <button className="nav-btn">
            <span>📊</span> Grades
          </button>
        </div>
      </div>

      <div className="dashboard-content">
        {/* Stats Cards */}
        <div className="stats-grid">
          <div className="stat-card">
            <div className="stat-value">{courses.length}</div>
            <div className="stat-label">Enrolled Courses</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{upcomingDeadlines.length}</div>
            <div className="stat-label">Upcoming Deadlines</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{overdueDeadlines.length}</div>
            <div className="stat-label">Overdue</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{grades.length}</div>
            <div className="stat-label">Graded Assignments</div>
          </div>
        </div>

        {/* Upcoming Deadlines */}
        <section className="dashboard-section">
          <div className="section-header">
            <h2>Upcoming Deadlines</h2>
            <p>Stay on top of your upcoming assignments and exams.</p>
          </div>
          
          <div className="deadlines-list">
            {upcomingDeadlines.length === 0 ? (
              <div className="empty-state">
                <p>No upcoming deadlines.</p>
              </div>
            ) : (
              upcomingDeadlines.map((d) => (
                <div key={d.id} className="deadline-card">
                  <div className="deadline-info">
                    <h3>{d.title}</h3>
                    <p>{d.courseCode} - {d.courseName}</p>
                  </div>
                  <div className="deadline-status">
                    <span className={`status-badge ${d.status}`}>{d.status}</span>
                    <span>{new Date(d.dueDate).toLocaleDateString()}</span>
                  </div>
                </div>
              ))}
            </div>
          </section>

          {/* Courses */}
          <section className="courses-section">
            <div className="section-header">
              <h2>My Courses</h2>
            </div>
            
            <div className="courses-grid">
              {courses.length === 0 ? (
                <div className="empty-state">
                  <p>No courses assigned yet.</p>
                </div>
              ) : (
                courses.map((course) => (
                  <div key={course.id} className="course-card">
                    <div className="course-info">
                      <h3>{course.title}</h3>
                      <p>{course.code}</p>
                    </div>
                    <div className="course-stats">
                      <span>{course.studentCount} students</span>
                      <span>{course.assignmentCount} assignments</p>
                      <span>{course.discussionCount} discussions</p>
                    </div>
                    <div className="course-actions">
                      <Link href={`/student/courses/${course.id}`} className="btn btn-primary">
                        View Course
                      </button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </section>

          {/* Grades Overview */}
          <section className="grades-section">
            <div className="section-header">
              <h2>Recent Grades</h2>
            </div>
            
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
                      <p>{g.assignmentTitle}</p>
                      <p>{g.courseCode}</p>
                    </div>
                    <div className="grade-detail">
                      <span className={`grade-badge ${getGradeColor(g.grade)}`}>{g.grade}</span>
                      <span>{g.score} / {g.maxScore}</span>
                    </div>
                  </div>
                ))
              )}
            </div>
          </section>
        )}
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

interface CourseOverviewType {
  id: string;
  title: string;
  code: string;
  instructorName: string;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
}

interface DeadlineItem {
  id: string;
  title: string;
  courseName: string;
  courseCode: string;
  type: string;
  dueDate: string;
  status: 'pending' | 'submitted' | 'graded' | 'overdue';
}

interface GradeItem {
  id: string;
  courseName: string;
  courseCode: string;
  assignmentTitle: string;
  grade: string;
  score: number;
  maxScore: number;
  gradedAt: string;
}