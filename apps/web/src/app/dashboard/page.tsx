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
  | 'profile'
  | 'materials';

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

interface CourseMaterial {
  id: EntityId;
  title: string;
  description: string;
  file_name: string;
  file_path: string;
  file_size: number;
  file_type: string;
  mime_type: string;
  uploaded_by: EntityId;
  reference_id: EntityId;
  reference_type: string;
  is_public: boolean;
  created_at: Date;
  updated_at: Date;
}

interface StudentMessage {
  id: EntityId;
  thread_id: EntityId;
  thread_title: string;
  course_id: EntityId;
  course_name: string;
  student_id: EntityId;
  student_name: string;
  student_email: string;
  message: string;
  created_at: Date;
  is_read: boolean;
}

interface CreateThreadData {
  title: string;
  content: string;
  course_id: EntityId;
}

interface CreateCourseData {
  title: string;
  code: string;
  description: string;
}

export default function DiscussionForumPage() {
  const [mode, setMode] = useState<ViewMode>('threads');
  const [viewMode, setViewMode] = useState<'threads' | 'replies'>('threads');
  
  // Discussion Thread state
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
  
  // Course Materials state
  const [courseMaterials, setCourseMaterials] = useState<CourseMaterial[]>([]);
  const [materialLoading, setMaterialLoading] = useState(false);
  const [materialError, setMaterialError] = useState<string | null>(null);
  
  // Student Messages state
  const [studentMessages, setStudentMessages] = useState<StudentMessage[]>([]);
  const [messageLoading, setMessageLoading] = useState(false);
  
  // Modal states
  const [showCreateThread, setShowCreateThread] = useState(false);
  const [showCreateCourse, setShowCreateCourse] = useState(false);
  const [showUploadMaterial, setShowUploadMaterial] = useState(false);
  const [selectedCourseForThread, setSelectedCourseForThread] = useState<EntityId | null>(null);
  
  // Form states
  const [threadTitle, setThreadTitle] = useState('');
  const [threadContent, setThreadContent] = useState('');
  const [threadCourseId, setThreadCourseId] = useState<EntityId>('');
  
  const [courseTitle, setCourseTitle] = useState('');
  const [courseCode, setCourseCode] = useState('');
  const [courseDescription, setCourseDescription] = useState('');
  
  const [materialTitle, setMaterialTitle] = useState('');
  const [materialDescription, setMaterialDescription] = useState('');
  const [materialFile, setMaterialFile] = useState<File | null>(null);

  const handleViewModeChange = (mode: ViewMode) => setMode(mode);

  const loadDiscussionThreads = async () => {
    setLoading(true);
    try {
      const mockThreads: DiscussionThreadSummary[] = [
        {
          id: 'thread-1',
          title: 'Question about Assignment 3',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          author_id: 'student-1',
          author_name: 'Alice Johnson',
          author_role: UserRole.STUDENT,
          reply_count: 5,
          last_reply_at: new Date(Date.now() - 3600000),
          created_at: new Date(Date.now() - 86400000 * 2),
          discussion_id: 'discussion-1',
          last_activity: new Date(Date.now() - 3600000),
        },
        {
          id: 'thread-2',
          title: 'Project proposal feedback needed',
          course_id: 'course-2',
          course_name: 'Data Structures and Algorithms',
          author_id: 'student-2',
          author_name: 'Bob Chen',
          author_role: UserRole.STUDENT,
          reply_count: 2,
          last_reply_at: new Date(Date.now() - 7200000),
          created_at: new Date(Date.now() - 86400000),
          discussion_id: 'discussion-2',
          last_activity: new Date(Date.now() - 7200000),
        },
        {
          id: 'thread-3',
          title: 'Quiz 3 results available',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          author_id: 'lecturer-1',
          author_name: 'Dr. Sarah Martinez',
          author_role: UserRole.LECTURER,
          reply_count: 12,
          last_reply_at: new Date(Date.now() - 1800000),
          created_at: new Date(Date.now() - 86400000 * 3),
          discussion_id: 'discussion-3',
          last_activity: new Date(Date.now() - 1800000),
        },
      ];
      setDiscussionThreads(mockThreads);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load threads');
    } finally {
      setLoading(false);
    }
  };

  const handleCreateThread = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!threadTitle.trim() || !threadContent.trim() || !threadCourseId) return;
    
    setLoading(true);
    try {
      const newThread: DiscussionThreadSummary = {
        id: `thread-${Date.now()}`,
        title: threadTitle,
        course_id: threadCourseId,
        course_name: courseNameMap[threadCourseId] || 'Unknown Course',
        author_id: 'lecturer-1',
        author_name: 'Dr. Sarah Martinez',
        author_role: UserRole.LECTURER,
        reply_count: 0,
        last_reply_at: new Date(),
        created_at: new Date(),
        discussion_id: `discussion-${Date.now()}`,
        last_activity: new Date(),
      };
      
      setDiscussionThreads([newThread, ...discussionThreads]);
      setThreadTitle('');
      setThreadContent('');
      setThreadCourseId('');
      setShowCreateThread(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create thread');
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
          assignment_id: 'assignment-1',
          assignment_title: 'Weekly Assignment #1: Introduction to HTML',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          student_id: 'student-1',
          student_name: 'Alice Johnson',
          student_email: 'alice.johnson@university.edu',
          status: 'submitted',
          submitted_at: new Date(Date.now() - 86400000 * 2),
          graded_at: undefined,
          score: undefined,
          max_score: 100,
          submission_id: 'submission-1',
        },
        {
          id: 'sub-2',
          assignment_id: 'assignment-2',
          assignment_title: 'Weekly Assignment #2: CSS Basics',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          student_id: 'student-2',
          student_name: 'Bob Chen',
          student_email: 'bob.chen@university.edu',
          status: 'graded',
          submitted_at: new Date(Date.now() - 86400000 * 3),
          graded_at: new Date(Date.now() - 86400000 * 2),
          score: 87,
          max_score: 100,
          submission_id: 'submission-2',
        },
        {
          id: 'sub-3',
          assignment_id: 'assignment-3',
          assignment_title: 'Algorithm Analysis',
          course_id: 'course-2',
          course_name: 'Data Structures and Algorithms',
          student_id: 'student-3',
          student_name: 'Carol Williams',
          student_email: 'carol.williams@university.edu',
          status: 'pending',
          submitted_at: undefined,
          graded_at: undefined,
          score: undefined,
          max_score: 50,
          submission_id: 'submission-3',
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
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          course_code: 'CS101',
          start_date: new Date(Date.now() + 86400000 * 5),
        },
        {
          id: 'event-2',
          title: 'Midterm Exam',
          type: 'examination',
          course_id: 'course-2',
          course_name: 'Data Structures and Algorithms',
          course_code: 'CS201',
          start_date: new Date(Date.now() + 86400000 * 14),
        },
        {
          id: 'event-3',
          title: 'Quiz 3',
          type: 'quiz',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          course_code: 'CS101',
          start_date: new Date(Date.now() + 86400000 * 2),
        },
        {
          id: 'event-4',
          title: 'Office Hours',
          type: 'meeting',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          course_code: 'CS101',
          start_date: new Date(Date.now() + 86400000 * 1),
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
          instructor_id: 'lecturer-1',
          instructor_name: 'Dr. Sarah Martinez',
          student_count: 45,
          assignment_count: 12,
          discussion_count: 8,
          created_at: new Date(Date.now() - 86400000 * 30),
        },
        {
          id: 'course-2',
          title: 'Data Structures and Algorithms',
          code: 'CS201',
          instructor_id: 'lecturer-1',
          instructor_name: 'Dr. Sarah Martinez',
          student_count: 38,
          assignment_count: 10,
          discussion_count: 6,
          created_at: new Date(Date.now() - 86400000 * 25),
        },
        {
          id: 'course-3',
          title: 'Web Development Fundamentals',
          code: 'CS301',
          instructor_id: 'lecturer-1',
          instructor_name: 'Dr. Sarah Martinez',
          student_count: 32,
          assignment_count: 8,
          discussion_count: 5,
          created_at: new Date(Date.now() - 86400000 * 20),
        },
      ];
      setCourses(mockCourses);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load courses');
    } finally {
      setCoursesLoading(false);
    }
  };

  const loadCourseMaterials = async () => {
    setMaterialLoading(true);
    try {
      const mockMaterials: CourseMaterial[] = [
        {
          id: 'mat-1',
          title: 'Introduction to Computer Science - Week 1 Slides',
          description: 'Lecture slides covering introduction to programming concepts',
          file_name: 'week1-slides.pdf',
          file_path: '/uploads/course-1/week1-slides.pdf',
          file_size: 2457600,
          file_type: 'application/pdf',
          mime_type: 'application/pdf',
          uploaded_by: 'lecturer-1',
          reference_id: 'course-1',
          reference_type: 'course',
          is_public: true,
          created_at: new Date(Date.now() - 86400000 * 5),
          updated_at: new Date(Date.now() - 86400000 * 5),
        },
        {
          id: 'mat-2',
          title: 'Introduction to Python Programming - Video Lecture',
          description: 'Video lecture covering Python basics including variables, data types, and control flow',
          file_name: 'python-basics.mp4',
          file_path: '/uploads/course-1/python-basics.mp4',
          file_size: 157286400,
          file_type: 'video/mp4',
          mime_type: 'video/mp4',
          uploaded_by: 'lecturer-1',
          reference_id: 'course-1',
          reference_type: 'course',
          is_public: true,
          created_at: new Date(Date.now() - 86400000 * 3),
          updated_at: new Date(Date.now() - 86400000 * 3),
        },
        {
          id: 'mat-3',
          title: 'CS201 Assignment 1 Template',
          description': 'Starter code template for Data Structures Assignment 1',
          file_name: 'assignment1-template.zip',
          file_path: '/uploads/course-2/assignment1-template.zip',
          file_size: 1048576,
          file_type: 'application/zip',
          mime_type: 'application/zip',
          uploaded_by: 'lecturer-1',
          reference_id: 'course-2',
          reference_type: 'course',
          is_public: true,
          created_at: new Date(Date.now() - 86400000 * 7),
          updated_at: new Date(Date.now() - 86400000 * 7),
        },
      ];
      setCourseMaterials(mockMaterials);
    } catch (err) {
      setMaterialError(err instanceof Error ? err.message : 'Failed to load materials');
    } finally {
      setMaterialLoading(false);
    }
  };

  const loadStudentMessages = async () => {
    setMessageLoading(true);
    try {
      const mockMessages: StudentMessage[] = [
        {
          id: 'msg-1',
          thread_id: 'thread-1',
          thread_title: 'Question about Assignment 3',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          student_id: 'student-1',
          student_name: 'Alice Johnson',
          student_email: 'alice.johnson@university.edu',
          message: 'I am having trouble with the for loop in my assignment. Can you help me understand how to iterate over a list?',
          created_at: new Date(Date.now() - 86400000 * 2),
          is_read: false,
        },
        {
          id: 'msg-2',
          thread_id: 'thread-2',
          thread_title: 'Project proposal feedback needed',
          course_id: 'course-2',
          course_name: 'Data Structures and Algorithms',
          student_id: 'student-2',
          student_name: 'Bob Chen',
          student_email: 'bob.chen@university.edu',
          message: 'Could you please review my project proposal and give me feedback on my approach?',
          created_at: new Date(Date.now() - 86400000),
          is_read: true,
        },
        {
          id: 'msg-3',
          thread_id: 'thread-3',
          thread_title: 'Quiz 3 results available',
          course_id: 'course-1',
          course_name: 'Introduction to Computer Science',
          student_id: 'student-3',
          student_name: 'Carol Williams',
          student_email: 'carol.williams@university.edu',
          message: 'I believe my answer to question 5 was correct. Could you please review my submission?',
          created_at: new Date(Date.now() - 86400000 * 3),
          is_read: false,
        },
      ];
      setStudentMessages(mockMessages);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load messages');
    } finally {
      setMessageLoading(false);
    }
  };

  const handleCreateThread = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!threadTitle.trim() || !threadContent.trim() || !threadCourseId) return;
    
    setLoading(true);
    try {
      const newThread: DiscussionThreadSummary = {
        id: `thread-${Date.now()}`,
        title: threadTitle,
        course_id: threadCourseId,
        course_name: courseNameMap[threadCourseId] || 'Unknown Course',
        author_id: 'lecturer-1',
        author_name: 'Dr. Sarah Martinez',
        author_role: UserRole.LECTURER,
        reply_count: 0,
        last_reply_at: new Date(),
        created_at: new Date(),
        discussion_id: `discussion-${Date.now()}`,
        last_activity: new Date(),
      };
      
      setDiscussionThreads([newThread, ...discussionThreads]);
      setThreadTitle('');
      setThreadContent('');
      setThreadCourseId('');
      setShowCreateThread(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create thread');
    } finally {
      setLoading(false);
    }
  };

  const handleCreateCourse = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!courseTitle.trim() || !courseCode.trim() || !courseDescription.trim()) return;
    
    setLoading(true);
    try {
      const newCourse: CourseOverview = {
        id: `course-${Date.now()}`,
        title: courseTitle,
        code: courseCode,
        instructor_id: 'lecturer-1',
        instructor_name: 'Dr. Sarah Martinez',
        student_count: 0,
        assignment_count: 0,
        discussion_count: 0,
        created_at: new Date(),
      };
      
      setCourses([newCourse, ...courses]);
      setCourseTitle('');
      setCourseCode('');
      setCourseDescription('');
      setShowCreateCourse(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create course');
    } finally {
      setLoading(false);
    }
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      setMaterialFile(file);
    }
  };

  const handleUploadMaterial = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!materialTitle.trim() || !materialFile) return;
    
    setMaterialLoading(true);
    try {
      const newMaterial: CourseMaterial = {
        id: `mat-${Date.now()}`,
        title: materialTitle,
        description: materialDescription,
        file_name: materialFile.name,
        file_path: `/uploads/course-1/${materialFile.name}`,
        file_size: materialFile.size,
        file_type: materialFile.name.split('.').pop() || 'file',
        mime_type: materialFile.type,
        uploaded_by: 'lecturer-1',
        reference_id: 'course-1',
        reference_type: 'course',
        is_public: true,
        created_at: new Date(),
        updated_at: new Date(),
      };
      
      setCourseMaterials([newMaterial, ...courseMaterials]);
      setMaterialTitle('');
      setMaterialDescription('');
      setMaterialFile(null);
      setShowUploadMaterial(false);
    } catch (err) {
      setMaterialError(err instanceof Error ? err.message : 'Failed to upload file');
    } finally {
      setMaterialLoading(false);
    }
  };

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
          <button
            className={`nav-btn ${mode === 'materials' ? 'active' : ''}`}
            onClick={() => setMode('materials')}
          >
            <span>📁</span> Course Materials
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
                  onClick={() => setShowCreateThread(true)}
                >
                  + Create Thread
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
                      <span className={`badge ${thread.author_role === 'student' ? 'badge-student' : 'badge-lecturer'}`}>
                        {thread.author_role}
                      </span>
                    </div>
                    <div className="thread-info">
                      <p className="course-info">
                        {courseNameMap[thread.course_id] || thread.course_name}
                      </p>
                      <p className="author-info">
                        by {thread.author_name} - {formatRelativeTime(thread.last_activity)}
                      </p>
                    </div>
                    <div className="thread-actions">
                      <span className="reply-count">{thread.reply_count} replies</span>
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
                      <h3>{sub.assignment_title}</h3>
                      <span className={`badge ${sub.status}`}>{sub.status}</span>
                    </div>
                    <div className="assignment-details">
                      <p className="course-info">
                        {courseNameMap[sub.course_id] || sub.course_name}
                      </p>
                      <div className="student-info">
                        <span>Student:</span> {sub.student_name}
                        <span>{sub.student_email}</span>
                      </div>
                      <div className="dates">
                        <span>Submitted: {formatDate(sub.submitted_at)}</span>
                        {sub.graded_at && (
                          <span>Graded: {formatDate(sub.graded_at)}</span>
                        )}
                      </div>
                      {sub.score !== undefined && (
                        <div className="grade">
                          Score: {sub.score} / {sub.max_score}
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
                        <span className={`event-type ${event.type}`}>{event.type}</span>
                        <span className="event-title">{event.title}</span>
                        <span className="course-info">
                          {event.course_code} - {event.course_name}
                        </span>
                      </div>
                      <div className="event-date">
                        {formatDate(event.start_date)}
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
                <button className="btn btn-primary" onClick={() => setShowCreateCourse(true)}>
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
                      <p>Students: {course.student_count}</p>
                      <p>Assignments: {course.assignment_count}</p>
                      <p>Discussions: {course.discussion_count}</p>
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
              {studentMessages.length === 0 ? (
                <div className="empty-state">
                  <p>No student messages yet.</p>
                </div>
              ) : (
                studentMessages.map((msg) => (
                  <div key={msg.id} className="student-message-card">
                    <div className="message-header">
                      <h4>{msg.student_name}</h4>
                      <span className={`badge ${msg.is_read ? 'badge-read' : 'badge-unread'}`}>
                        {msg.is_read ? 'Read' : 'Unread'}
                      </span>
                    </div>
                    <div className="message-content">
                      <p className="course-info">{msg.course_name}</p>
                      <p>{msg.message}</p>
                      <p className="message-time">{formatDate(msg.created_at)}</p>
                    </div>
                  </div>
                ))
              )}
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

        {/* Course Materials View */}
        {mode === 'materials' && (
          <section className="materials-section">
            <div className="section-header">
              <h2>Course Materials</h2>
              <div className="material-actions">
                <button className="btn btn-primary" onClick={() => setShowUploadMaterial(true)}>
                  + Upload Material
                </button>
              </div>
            </div>
            
            <div className="materials-grid">
              {courseMaterials.length === 0 ? (
                <div className="empty-state">
                  <p>No course materials found.</p>
                </div>
              ) : (
                courseMaterials.map((material) => (
                  <div key={material.id} className="material-card">
                    <div className="material-info">
                      <div className="material-icon">
                        {material.file_type === 'video/mp4' ? '🎥' : 
                         material.file_type === 'application/pdf' ? '📄' :
                         material.file_type.startsWith('image/') ? '🖼️' : '📄'}
                      </div>
                      <div className="material-details">
                        <h4>{material.title}</h4>
                        <p className="material-description">{material.description}</p>
                        <p className="material-meta">
                          {material.file_name} • {Math.round((material.file_size / 1024 / 1024) * 100) / 100} MB
                        </p>
                      </div>
                    </div>
                    <div className="material-actions">
                      <button className="btn btn-primary" onClick={() => { /* download */ }}>
                        <span>⬇</span> Download
                      </button>
                    </div>
                  </div>
                ))}
              )}
            </div>
            
            <div className="upload-section">
              <div className="upload-card">
                <div className="upload-header">
                  <h3>Upload Course Material</h3>
                  <p>Upload videos, documents, and other course materials</p>
                </div>
                <div className="upload-form">
                  <div className="form-group">
                    <label>Material Title</label>
                    <input 
                      type="text" 
                      value={materialTitle}
                      onChange={(e) => setMaterialTitle(e.target.value)}
                      placeholder="Enter material title"
                    />
                  </div>
                  <div className="form-group">
                    <label>Description</label>
                    <textarea
                      value={materialDescription}
                      onChange={(e) => setMaterialDescription(e.target.value)}
                      rows={3}
                      placeholder="Describe this material"
                    />
                  </div>
                  <div className="form-group">
                    <label>Select File</label>
                    <div className="file-upload">
                      <input
                        type="file"
                        onChange={handleFileChange}
                        accept="video/*,application/pdf,.doc,.docx,.ppt,.pptx,.zip,.zip"
                      />
                      {materialFile && (
                        <span className="selected-file">
                          {materialFile.name} ({Math.round(materialFile.size / 1024)} KB)
                        </span>
                      )}
                    </div>
                  </div>
                  <div className="form-actions">
                    <button className="btn btn-primary" onClick={handleUploadMaterial} disabled={!materialTitle || !materialFile}>
                      Upload File
                    </button>
                    <button className="btn btn-secondary" onClick={() => setShowUploadMaterial(false)}>
                      Cancel
                    </button>
                  </div>
                </div>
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