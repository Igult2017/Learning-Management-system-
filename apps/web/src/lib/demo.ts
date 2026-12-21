// Fallback data so the portal is viewable when the API is not reachable.
// Clearly labelled as demo everywhere it is shown.
import type { Deadline, Notification } from './api';

export const demoUser = {
  id: 'demo-student',
  email: 'student@intls.edu',
  first_name: 'Amina',
  last_name: 'Okoro',
  role: 'Student',
  status: 'Active',
  email_verified: true,
};

export const demoNotifications: Notification[] = [
  {
    id: 'n1',
    user_id: 'demo-student',
    notification_type: 'Announcement',
    title: 'Office hours moved to Thursday',
    message: 'Tutor hours are now Thursday 3–5pm in Room 204.',
    reference_id: null,
    reference_type: null,
    is_read: false,
    read_at: null,
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 2).toISOString(),
  },
  {
    id: 'n2',
    user_id: 'demo-student',
    notification_type: 'DeadlineReminder',
    title: 'Essay 2 due tomorrow',
    message: 'Submit your essay before 11:59pm tomorrow.',
    reference_id: null,
    reference_type: null,
    is_read: false,
    read_at: null,
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 26).toISOString(),
  },
  {
    id: 'n3',
    user_id: 'demo-student',
    notification_type: 'Grade',
    title: 'Quiz 3 graded',
    message: 'Your quiz 3 score has been posted to the gradebook.',
    reference_id: null,
    reference_type: null,
    is_read: true,
    read_at: new Date(Date.now() - 1000 * 60 * 60 * 60).toISOString(),
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 60).toISOString(),
  },
];

export const demoAnnouncements = [
  {
    id: 'a1',
    course_id: 'cs101',
    author_id: 'demo-student',
    title: 'Welcome to CS 101',
    content: 'This course covers programming fundamentals. Check the calendar for the schedule.',
    is_published: true,
    published_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 3).toISOString(),
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 3).toISOString(),
    updated_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 3).toISOString(),
  },
  {
    id: 'a2',
    course_id: 'math201',
    author_id: 'demo-student',
    title: 'Midterm scope released',
    content: 'The midterm covers chapters 1–4. A review session is scheduled this week.',
    is_published: true,
    published_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 1).toISOString(),
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 1).toISOString(),
    updated_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 1).toISOString(),
  },
];

export const demoFiles = [
  {
    id: 'f1',
    file_name: 'cs101-syllabus.pdf',
    file_path: '/library/cs101-syllabus.pdf',
    file_size: 245_000,
    file_type: 'Pdf',
    mime_type: 'application/pdf',
    uploaded_by: 'demo-student',
    reference_id: 'cs101',
    reference_type: 'course',
    is_public: true,
    checksum: 'abc123',
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 5).toISOString(),
    updated_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 5).toISOString(),
  },
  {
    id: 'f2',
    file_name: 'math201-notes.pdf',
    file_path: '/library/math201-notes.pdf',
    file_size: 1_200_000,
    file_type: 'Pdf',
    mime_type: 'application/pdf',
    uploaded_by: 'demo-student',
    reference_id: 'math201',
    reference_type: 'course',
    is_public: true,
    checksum: 'def456',
    created_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 2).toISOString(),
    updated_at: new Date(Date.now() - 1000 * 60 * 60 * 24 * 2).toISOString(),
  },
];

export const demoDeadlines: Deadline[] = [
  {
    id: 'd1',
    title: 'Essay 2: Academic Writing',
    description: 'Analyze a primary source using at least three citations.',
    deadline_type: 'Assignment',
    course_name: 'English Composition',
    due_date: new Date(Date.now() + 1000 * 60 * 60 * 24 * 2).toISOString(),
    is_active: true,
  },
  {
    id: 'd2',
    title: 'Midterm Exam - Calculus II',
    description: 'Covers chapters 1–4. Closed book.',
    deadline_type: 'Examination',
    course_name: 'Calculus II',
    due_date: new Date(Date.now() + 1000 * 60 * 60 * 24 * 5).toISOString(),
    is_active: true,
  },
  {
    id: 'd3',
    title: 'Lab Report 1 - Physics',
    description: 'Submit the kinematics lab report with data tables.',
    deadline_type: 'Assignment',
    course_name: 'Physics for Scientists',
    due_date: new Date(Date.now() - 1000 * 60 * 60 * 24).toISOString(),
    is_active: true,
  },
];