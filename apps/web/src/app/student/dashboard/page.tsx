'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listStudentCourses,
  listStudentGrades,
  listStudentAssignments,
  listStudentAnnouncements,
  listStudentNotifications,
  markAllNotificationsAsRead,
  getUnreadNotificationCount,
  StudentCourse,
  StudentGrade,
  StudentAssignment,
  StudentAnnouncement,
  StudentNotification,
} from '@/lib/api';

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
  const [courses, setCourses] = useState<CourseOverview[]>([]);
  const [deadlines, setDeadlines] = useState<StudentAssignment[]>([]);
  const [grades, setGrades] = useState<StudentGrade[]>([]);
  const [announcements, setAnnouncements] = useState<StudentAnnouncement[]>([]);
  const [notifications, setNotifications] = useState<StudentNotification[]>([]);
  const [unreadCount, setUnreadCount] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    setLoading(true);
    setError(null);
    try {
      const [coursesRes, assignmentsRes, gradesRes, announcementsRes, notificationsRes, unreadCountRes] = await Promise.all([
        listStudentCourses(1, 20),
        listStudentAssignments(undefined, 1, 20),
        listStudentGrades(1, 20),
        listStudentAnnouncements(undefined, 1, 5),
        listStudentNotifications(1, 5),
        getUnreadNotificationCount(),
      ]);
      setCourses(coursesRes.data.map(c => ({
        id: c.id,
        title: c.title,
        code: c.code,
        instructorName: c.instructorName,
        studentCount: c.studentCount,
        assignmentCount: c.assignmentCount,
        discussionCount: c.discussionCount,
      }));
      setDeadlines(assignmentsRes.data);
      setGrades(gradesRes.data);
      setAnnouncements(announcementsRes.data);
      setNotifications(notificationsRes.data);
      setUnreadCount(unreadCountRes.count);
    } catch (err: any) {
      setError(err.message || 'Failed to load dashboard data');
    } finally {
      setLoading(false);
    }
  };

  const getStatusBadge = (status: string) => {
    const colors: Record<string, string> = {
      pending: 'badge-warning',
      submitted: 'badge-info',
      graded: 'badge-success',
      overdue: 'badge-error',
      draft: 'badge-secondary',
      published: 'badge-success',
      closed: 'badge-default',
    };
    return (
      <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
        {status}
      </span>
    );
  };

  const getGradeColor = (grade: string): string => {
    switch (grade.charAt(0)) {
      case 'A': return 'grade-a';
      case 'B': return 'grade-b';
      case 'C': return 'grade-c';
      case 'D': return 'grade-d';
      default: return 'grade-f';
    }
  };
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

  const upcomingDeadlines = deadlines.filter(d => d.dueDate && new Date(d.dueDate) > new Date()).slice(0, 5);
  const overdueDeadlines = deadlines.filter(d => d.dueDate && new Date(d.dueDate) < new Date() && d.status !== 'graded');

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
              ))
            )}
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
                    <span>{course.assignmentCount} assignments</span>
                    <span>{course.discussionCount} discussions</span>
                  </div>
                  <div className="course-actions">
                    <Link href={`/student/courses/${course.id}`} className="btn btn-primary">
                      View Course
                    </Link>
                  </div>
                </div>
              ))
            )}
          </div>
        </section>

        {/* Announcements */}
        <section className="announcements-section">
          <div className="section-header">
            <h2>Announcements</h2>
            <Link href="/student/announcements" className="view-all">View All</Link>
          </div>

          <div className="announcements-list">
            {announcements.length === 0 ? (
              <div className="empty-state">
                <p>No announcements.</p>
              </div>
            ) : (
              announcements.map((announcement) => (
                <div key={announcement.id} className="announcement-card">
                  <div className="announcement-header">
                    <h3>{announcement.title}</h3>
                    <span className="course-tag">{announcement.course_name}</span>
                  </div>
                  <p className="announcement-content">{announcement.content}</p>
                  <div className="announcement-meta">
                    <span className="announcement-date">
                      {announcement.published_at ? new Date(announcement.published_at).toLocaleDateString() : 'Draft'}
                    </span>
                  </div>
                </div>
              ))
            )}
          </div>
        </section>

        {/* Notifications */}
        <section className="notifications-section">
          <div className="section-header">
            <h2>Notifications</h2>
            <div className="notification-actions">
              {unreadCount > 0 && (
                <button
                  className="btn btn-secondary btn-sm"
                  onClick={async () => {
                    await markAllNotificationsAsRead();
                    setNotifications(n => n.map(n => ({ ...n, is_read: true })));
                    setUnreadCount(0);
                  }}
                >
                  Mark All Read ({unreadCount})
                </button>
              )}
              <Link href="/student/notifications" className="view-all">View All</Link>
            </div>
          </div>

          <div className="notifications-list">
            {notifications.length === 0 ? (
              <div className="empty-state">
                <p>No notifications.</p>
              </div>
            ) : (
              notifications.map((notification) => (
                <div key={notification.id} className={`notification-card ${!notification.is_read ? 'unread' : ''}`}>
                  <div className="notification-header">
                    <h4>{notification.title}</h4>
                    {notification.type && <span className="notification-type">{notification.type}</span>}
                  </div>
                  <p className="notification-message">{notification.message}</p>
                  <div className="notification-meta">
                    <span className="notification-time">{new Date(notification.created_at).toLocaleDateString()}</span>
                    {!notification.is_read && <span className="unread-indicator">●</span>}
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
                    <p>{g.assignmentTitle || g.examinationTitle || g.quizTitle || 'Assignment'}</p>
                    <p>{g.courseCode}</p>
                  </div>
                  <div className="grade-detail">
                    <span className={`grade-badge ${getGradeColor(g.letterGrade)}`}>{g.letterGrade}</span>
                    <span>{g.score} / {g.maxScore}</span>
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