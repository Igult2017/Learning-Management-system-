'use client';

import { useEffect, useState, useCallback } from 'react';
import Link from 'next/link';
import {
  EntityId,
  UserRole,
  Pagination,
  SortDirection,
  PaginatedResult,
} from 'domain/value_objects';
import {
  DiscussionThread,
  DiscussionPost,
  DiscussionReaction,
} from 'domain/entities';
import { useAuth } from '@/lib/auth';

interface DiscussionThreadSummary {
  id: EntityId;
  title: string;
  courseId: EntityId;
  courseName: string;
  authorId: EntityId;
  authorName: string;
  authorRole: UserRole;
  replyCount: number;
  lastReplyAt?: Date;
  createdAt: Date;
  lastActivity: Date;
  discussionId: EntityId;
}

interface AssignmentSubmissionSummary {
  id: EntityId;
  assignmentId: EntityId;
  assignmentTitle: string;
  courseId: EntityId;
  courseName: string;
  studentId: EntityId;
  studentName: string;
  studentEmail: string;
  status: 'submitted' | 'graded' | 'pending';
  submittedAt?: Date;
  gradedAt?: Date;
  score?: number;
  maxScore?: number;
  submissionId: EntityId;
}

interface CourseOverview {
  id: EntityId;
  title: string;
  code: string;
  instructorId: EntityId;
  instructorName: string;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
  createdAt: Date;
}

type ViewMode =
  | 'threads'
  | 'assignments'
  | 'calendar'
  | 'courses'
  | 'students'
  | 'profile';

interface CalendarEvent {
  id: string;
  title: string;
  type: 'assignment' | 'exam' | 'quiz' | 'deadline' | 'meeting';
  startDate: Date;
  endDate?: Date;
  courseId: EntityId;
  courseName: string;
  courseCode: string;
  location?: string;
}

export default function DiscussionForumPage() {
  const [mode, setMode] = useState<ViewMode>('threads');
  const [viewMode, setViewMode] = useState<'threads' | 'replies'>('threads');
  
  // Discussion state
  const [discussionThreads, setDiscussionThreads] = useState<DiscussionThreadSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [pagination, setPagination] = useState<{ page: number; perPage: number; total: number }>({ page: 1, perPage: 10, total: 0 });
  
  // Assignment state
  const [assignments, setAssignments] = useState<AssignmentSubmissionSummary[]>([]);
  const [assignmentLoading, setAssignmentLoading] = useState(false);
  const [assignmentError, setAssignmentError] = useState<string | null>(null);
  
  // Calendar state
  const [calendarEvents, setCalendarEvents] = useState<CalendarEvent[]>([]);
  const [calendarLoading, setCalendarLoading] = useState(false);
  
  // Courses state
  const [courses, setCourses] = useState<CourseOverview[]>([]);
  const [coursesLoading, setCoursesLoading] = useState(false);

  // Handlers
  const handleViewModeChange = (mode: ViewMode) => setMode(mode);
  
  const loadDiscussionThreads = async () => {
    setLoading(true);
    try {
      // Simulated data - in production, call API
      const mockThreads: DiscussionThreadSummary[] = [
        {
          id: 'thread-1',
          title: 'Question about Assignment 3',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          authorId: 'student-1',
          authorName: 'Alice Johnson',
          authorRole: UserRole.STUDENT,
          replyCount: 5,
          lastReplyAt: new Date(Date.now() - 3600000),
          createdAt: new Date(Date.now() - 86400000 * 2),
          discussionId: 'discussion-1',
          lastActivity: new Date(Date.now() - 3600000),
        },
        {
          id: 'thread-2',
          title': 'Project proposal feedback needed',
          courseId: 'course-2',
          courseName: 'Data Structures and Algorithms',
          authorId: 'student-2',
          authorName: 'Bob Chen',
          authorRole: UserRole.STUDENT,
          replyCount: 2,
          lastReplyAt: new Date(Date.now() - 7200000),
          createdAt: new Date(Date.now() - 86400000),
          discussionId: 'discussion-2',
          lastActivity: new Date(Date.now() - 7200000),
        },
        {
          id: 'thread-3',
          title': 'Quiz 3 results available',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          authorId: 'lecturer-1',
          authorName: 'Dr. Sarah Martinez',
          authorRole: UserRole.LECTURER,
          replyCount: 12,
          lastReplyAt: new Date(Date.now() - 1800000),
          createdAt: new Date(Date.now() - 86400000 * 3),
          discussionId: 'discussion-3',
          lastActivity: new Date(Date.now() - 1800000),
        },
      ];
      setDiscussionThreads(mockThreads);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load threads');
    } finally {
      setLoading(false);
    }
  };

  const loadAssignments = async () => {
    setAssignmentLoading(true);
    try {
      const mockAssignments: AssignmentSubmissionSummary[] = [
        {
          id: 'sub-1',
          assignmentId: 'assignment-1',
          assignmentTitle: 'Weekly Assignment #1: Introduction to HTML',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          studentId: 'student-1',
          studentName: 'Alice Johnson',
          studentEmail: 'alice.johnson@university.edu',
          status: 'submitted',
          submittedAt: new Date(Date.now() - 86400000 * 2),
          gradedAt: undefined,
          score: undefined,
          maxScore: 100,
          submissionId: 'submission-1',
        },
        {
          id: 'sub-2',
          assignmentId: 'assignment-2',
          assignmentTitle: 'Weekly Assignment #2: CSS Basics',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          studentId: 'student-2',
          studentName: 'Bob Chen',
          studentEmail: 'bob.chen@university.edu',
          status: 'graded',
          submittedAt: new Date(Date.now() - 86400000 * 3),
          gradedAt: new Date(Date.now() - 86400000 * 2),
          score: 87,
          maxScore: 100,
          submissionId: 'submission-2',
        },
        {
          id: 'sub-3',
          assignmentId: 'assignment-3',
          assignmentTitle: 'Algorithm Analysis',
          courseId: 'course-2',
          courseName: 'Data Structures and Algorithms',
          studentId: 'student-3',
          studentName: 'Carol Williams',
          studentEmail: 'carol.williams@university.edu',
          status: 'pending',
          submittedAt: undefined,
          gradedAt: undefined,
          score: undefined,
          maxScore: 50,
          submissionId: 'submission-3',
        },
      ];
      setAssignments(mockAssignments);
    } catch (err) {
      setAssignmentError(err instanceof Error ? err.message : 'Failed to load assignments');
    } finally {
      setAssignmentLoading(false);
    }
  };

  const loadCalendarEvents = async () => {
    setCalendarLoading(true);
    try {
      const mockEvents: CalendarEvent[] = [
        {
          id: 'event-1',
          title: 'Assignment 3 Due',
          type: 'assignment',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          courseCode: 'CS101',
          startDate: new Date(Date.now() + 86400000 * 5),
        },
        {
          id: 'event-2',
          title: 'Midterm Exam',
          type: 'examination',
          courseId: 'course-2',
          courseName: 'Data Structures and Algorithms',
          courseCode: 'CS201',
          startDate: new Date(Date.now() + 86400000 * 14),
        },
        {
          id: 'event-3',
          title: 'Quiz 3',
          type: 'quiz',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          courseCode: 'CS101',
          startDate: new Date(Date.now() + 86400000 * 2),
        },
        {
          id: 'event-4',
          title: 'Office Hours',
          type: 'meeting',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          courseCode: 'CS101',
          startDate: new Date(Date.now() + 86400000 * 1),
        },
      ];
      setCalendarEvents(mockEvents);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load calendar');
    } finally {
      setCalendarLoading(false);
    }
  };

  const loadCourses = async () => {
    setCoursesLoading(true);
    try {
      const mockCourses: CourseOverview[] = [
        {
          id: 'course-1',
          title: 'Introduction to Computer Science',
          code: 'CS101',
          instructorId: 'lecturer-1',
          instructorName: 'Dr. Sarah Martinez',
          studentCount: 45,
          assignmentCount: 12,
          discussionCount: 8,
          createdAt: new Date(Date.now() - 86400000 * 30),
        },
        {
          id: 'course-2',
          title: 'Data Structures and Algorithms',
          code: 'CS201',
          instructorId: 'lecturer-1',
          instructorName: 'Dr. Sarah Martinez',
          studentCount: 38,
          assignmentCount: 10,
          discussionCount: 6,
          createdAt: new Date(Date.now() - 86400000 * 25),
        },
        {
          id: 'course-3',
          title: 'Web Development Fundamentals',
          code: 'CS301',
          instructorId: 'lecturer-1',
          instructorName: 'Dr. Sarah Martinez',
          studentCount: 32,
          assignmentCount: 8,
          discussionCount: 5,
          createdAt: new Date(Date.now() - 86400000 * 20),
        },
      ];
      setCourses(mockCourses);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load courses');
    } finally {
      setCoursesLoading(false);
    }
  };

  useEffect(() => {
    loadDiscussionThreads();
    loadAssignments();
    loadCalendarEvents();
    loadCourses();
  }, []);

  return (
    <div className="instructor-dashboard">
      {/* Header */}
      <div className="dashboard-header">
        <div className="header-content">
          <div className="user-info">
            <div className="avatar">
              <img src="/api/users/lecturer-1/avatar" alt="Instructor avatar" />
            </div>
            <div className="user-info-text">
              <h1>Dr. Sarah Martinez</h1>
              <p>Senior Lecturer - Computer Science Department</p>
            </div>
            <div className="profile-actions">
              <button className="btn btn-secondary" onClick={() => setMode('profile')}>
                Edit Profile
              </button>
            </div>
          </div>
        </div>
        
        <div className="main-nav">
          <button
            className={`nav-btn ${mode === 'threads' ? 'active' : ''}`}
            onClick={() => setMode('threads')}
          >
            <span>💬</span> Discussion Threads
          </button>
          <button
            className={`nav-btn ${mode === 'assignments' ? 'active' : ''}`}
            onClick={() => setMode('assignments')}
          >
            <span>📝</span> Assignments
          </button>
          <button
            className={`nav-btn ${mode === 'calendar' ? 'active' : ''}`}
            onClick={() => setMode('calendar')}
          >
            <span>📅</span> Calendar
          </button>
          <button
            className={`nav-btn ${mode === 'courses' ? 'active' : ''}`}
            onClick={() => setMode('courses')}
          >
            <span>📚</span> My Courses
          </button>
          <button
            className={`nav-btn ${mode === 'students' ? 'active' : ''}`}
            onClick={() => setMode('students')}
          >
            <span>👥</span> My Students
          </button>
        </div>
      </div>

      <div className="dashboard-content">
        {/* Threads View */}
        {mode === 'threads' && (
          <section className="discussion-section">
            <div className="section-header">
              <h2>Discussion Threads</h2>
              <div className="thread-actions">
                <button
                  className="btn btn-primary"
                  onClick={() => setViewMode('threads')}
                >
                  🧵 All Threads
                </button>
                <button
                  className={`btn btn-secondary ${viewMode === 'replies' ? 'active' : ''}`}
                  onClick={() => setViewMode('replies')}
                >
                  💬 My Replies
                </button>
              </div>
            </div>
            
            <div className="threads-list">
              {discussionThreads.length === 0 ? (
                <div className="empty-state">
                  <p>No discussion threads found.</p>
                </div>
              ) : (
                discussionThreads.map((thread) => (
                  <div key={thread.id} className="thread-card">
                    <div className="thread-header">
                      <h3>{thread.title}</h3>
                      <span className={`badge ${thread.authorRole === 'student' ? 'badge-student' : 'badge-lecturer'}`}>
                        {thread.authorRole}
                      </span>
                    </div>
                    <div className="thread-info">
                      <p className="course-info">
                        {courseNameMap[thread.courseId] || thread.courseName}
                      </p>
                      <p className="author-info">
                        by {thread.authorName} - {formatRelativeTime(thread.lastActivity)}
                      </p>
                    </div>
                    <div className="thread-actions">
                      <span className="reply-count">{thread.replyCount} replies</span>
                      <Link href={`/discussion/${thread.id}`} className="btn btn-sm btn-primary">
                        View Thread
                      </Link>
                    </div>
                  </div>
                ))
              )}
            </div>
          </section>
        )}

        {/* Assignments View */}
        {mode === 'assignments' && (
          <section className="assignments-section">
            <div className="section-header">
              <h2>Assignment Management</h2>
              <div className="assignment-actions">
                <button className="btn btn-primary" onClick={() => setMode('create-assignment')}>
                  + Create Assignment
                </button>
              </div>
            </div>

            <div className="assignments-grid">
              {assignments.length === 0 ? (
                <div className="empty-state">
                  <p>No assignments found.</p>
                </div>
              ) : (
                assignments.map((sub) => (
                  <div key={sub.id} className="assignment-card">
                    <div className="assignment-header">
                      <h3>{sub.assignmentTitle}</h3>
                      <span className={`badge ${sub.status}`}>{sub.status}</span>
                    </div>
                    <div className="assignment-details">
                      <p className="course-info">
                        {courseNameMap[sub.courseId] || sub.courseName}
                      </p>
                      <div className="student-info">
                        <span>Student:</span> {sub.studentName}
                        <span>{sub.studentEmail}</span>
                      </div>
                      <div className="dates">
                        <span>Submitted: {formatDate(sub.submittedAt)}</span>
                        {sub.gradedAt && (
                          <span>Graded: {formatDate(sub.gradedAt)}</span>
                        )}
                      </div>
                      {sub.score !== undefined && (
                        <div className="grade">
                          Score: {sub.score} / {sub.maxScore}
                        </div>
                      )}
                    </div>
                    <div className="assignment-actions">
                      <button className="btn btn-primary">View Submission</button>
                      <button className="btn btn-secondary">Grade</button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </section>
        )}

        {/* Calendar View */}
        {mode === 'calendar' && (
          <section className="calendar-section">
            <div className="section-header">
              <h2>Academic Calendar</h2>
              <div className="calendar-actions">
                <button className="btn btn-primary">
                  + Add Event
                </button>
              </div>
            </div>
            
            <div className="calendar-grid">
              <div className="calendar-header">
                <span>Course</span>
                <span>Event</span>
                <span>Date</span>
                <span>Time</span>
              </div>
              <div className="calendar-list">
                {calendarEvents.length === 0 ? (
                  <div className="empty-state">
                    <p>No upcoming events.</p>
                  </div>
                ) : (
                  calendarEvents.map((event) => (
                    <div key={event.id} className="calendar-item">
                      <div className="event-info">
                        <span className={`event-type ${event.type}`}>{event.eventType}</span>
                        <span className="event-title">{event.title}</span>
                        <span className="course-info">
                          {event.courseCode} - {event.courseName}
                        </span>
                      </div>
                      <div className="event-date">
                        {formatDate(event.startDate)}
                      </div>
                    </div>
                  ))
                )}
              </div>
            </div>
          </section>
        )}

        {/* Courses View */}
        {mode === 'courses' && (
          <section className="courses-section">
            <div className="section-header">
              <h2>My Courses</h2>
              <div className="course-actions">
                <button className="btn btn-primary">
                  + Create New Course
                </button>
              </div>
            </div>

            <div className="courses-grid">
              {courses.length === 0 ? (
                <div className="empty-state">
                  <p>No courses assigned yet.</p>
                </div>
              ) : (
                courses.map((course) => (
                  <div key={course.id} className="course-card">
                    <div className="course-header">
                      <h3>{course.title}</h3>
                      <span className="course-code">{course.code}</span>
                    </div>
                    <div className="course-details">
                      <p>Students: {course.studentCount}</p>
                      <p>Assignments: {course.assignmentCount}</p>
                      <p>Discussions: {course.discussionCount}</p>
                    </div>
                    <div className="course-actions">
                      <button className="btn btn-primary">View Course</button>
                      <button className="btn btn-secondary">Add Assignment</button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </section>
        )}

        {/* Students View */}
        {mode === 'students' && (
          <section className="students-section">
            <div className="section-header">
              <h2>My Students</h2>
            </div>
            <div className="students-list">
              {/* Placeholder - would load student list */}
              <div className="empty-state">
                <p>Student management coming soon.</p>
              </div>
            </div>
          </section>
        )}

        {/* Profile View */}
        {mode === 'profile' && (
          <section className="profile-section">
            <div className="section-header">
              <h2>Profile Settings</h2>
            </div>
            <div className="profile-form">
              <div className="form-group">
                <label>Full Name</label>
                <input type="text" value="Dr. Sarah Martinez" readOnly />
              </div>
              <div className="form-group">
                <label>Email</label>
                <input type="email" value="sarah.martinez@university.edu" readOnly />
              </div>
              <div className="form-group">
                <label>Department</label>
                <input type="text" value="Computer Science" readOnly />
              </div>
              <div className="form-group">
                <label>Employee ID</label>
                <input type="text" value="FAC-2024-001" readOnly />
              </div>
              <div className="form-actions">
                <button className="btn btn-primary">Update Profile</button>
                <button className="btn btn-secondary">Change Password</button>
              </div>
            </div>
          </section>
        )}
      </div>
    </div>
  );
}

function formatDate(iso: string | Date) {
  const d = new Date(iso);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}

function formatRelativeTime(date: Date | string) {
  const d = new Date(date);
  const now = new Date();
  const diff = d.getTime() - now.getTime();
  const days = Math.ceil(diff / (1000 * 60 * 60 * 24));
  if (days === 0) return 'Today';
  if (days === 1) return 'Yesterday';
  if (days > 0 && days <= 7) return `${days} days ago`;
  return d.toLocaleDateString();
}

// Helper type for course name mapping (in real app this would come from API)
const courseNameMap: Record<string, string> = {
  'course-1': 'Introduction to Computer Science',
  'course-2': 'Data Structures and Algorithms',
  'course-3': 'Web Development Fundamentals',
};