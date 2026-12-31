// Instructor API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface InstructorCourse {
  id: string;
  code: string;
  name: string;
  title: string;
  description?: string;
  credits: number;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
  status: string;
  instructorName: string;
  instructorEmail: string;
}

export interface InstructorStudent {
  id: string;
  user_id: string;
  registration_number: string;
  email: string;
  first_name: string;
  last_name: string;
  phone?: string;
  status: string;
  course_id?: string;
  course_name?: string;
}

export interface InstructorCommunication {
  id: string;
  instructor_id: string;
  course_id?: string;
  recipient_type: "course_students" | "all_students" | "specific_students";
  recipient_ids?: string[];
  subject: string;
  message: string;
  channel: "email" | "sms" | "whatsapp";
  sent_at: string;
  status: string;
  sent_count: number;
}

export interface SendInstructorCommunicationData {
  course_id?: string;
  recipient_type: "course_students" | "all_students" | "specific_students";
  recipient_ids?: string[];
  subject: string;
  message: string;
  channel: "email" | "sms" | "whatsapp";
}

export interface InstructorCommunicationTemplate {
  id: string;
  instructor_id: string;
  name: string;
  subject: string;
  body: string;
  channel: "email" | "sms" | "whatsapp";
  created_at: string;
}

export interface InstructorCommunicationTemplateCreateData {
  name: string;
  subject: string;
  body: string;
  channel: "email" | "sms" | "whatsapp";
}

/**
 * Get instructor's courses
 */
export async function listInstructorCourses(
  page = 1,
  perPage = 20,
): Promise<{ data: InstructorCourse[]; total: number }> {
  return apiFetch(`/instructor/courses?page=${page}&per_page=${perPage}`);
}

/**
 * Get students for a specific course (for instructor)
 */
export async function listCourseStudents(
  courseId: string,
  page = 1,
  perPage = 50,
): Promise<{ data: InstructorStudent[]; total: number }> {
  return apiFetch(
    `/instructor/courses/${courseId}/students?page=${page}&per_page=${perPage}`,
  );
}

/**
 * Get all students across instructor's courses
 */
export async function listAllInstructorStudents(
  page = 1,
  perPage = 50,
): Promise<{ data: InstructorStudent[]; total: number }> {
  return apiFetch(`/instructor/students?page=${page}&per_page=${perPage}`);
}

/**
 * Send bulk communication to students
 */
export async function sendInstructorCommunication(
  data: SendInstructorCommunicationData,
): Promise<{ data: InstructorCommunication }> {
  return apiFetch("/instructor/communication/send", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get instructor's communication history
 */
export async function listInstructorCommunicationHistory(
  page = 1,
  perPage = 20,
): Promise<{ data: InstructorCommunication[]; total: number }> {
  return apiFetch(
    `/instructor/communication/history?page=${page}&per_page=${perPage}`,
  );
}

/**
 * Get instructor's communication templates
 */
export async function listInstructorCommunicationTemplates(
  page = 1,
  perPage = 20,
): Promise<{ data: InstructorCommunicationTemplate[]; total: number }> {
  return apiFetch(
    `/instructor/communication/templates?page=${page}&per_page=${perPage}`,
  );
}

/**
 * Create communication template
 */
export async function createInstructorCommunicationTemplate(
  data: InstructorCommunicationTemplateCreateData,
): Promise<{ data: InstructorCommunicationTemplate }> {
  return apiFetch("/instructor/communication/templates", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get instructor's assignments for a course
 */
export interface InstructorAssignment {
  id: string;
  course_id: string;
  course_name: string;
  title: string;
  description: string;
  instructions?: string;
  max_score: number;
  weight: number;
  due_date: string;
  late_deadline?: string;
  allowed_file_types: string[];
  max_file_size_mb: number;
  max_submission_attempts: number;
  allow_resubmission: boolean;
  status: string;
  submission_count: number;
  graded_count: number;
  pending_count: number;
  created_at: string;
  updated_at: string;
}

export async function listInstructorAssignments(
  courseId?: string,
  page = 1,
  perPage = 20,
): Promise<{ data: InstructorAssignment[]; total: number }> {
  const courseParam = courseId ? `&course_id=${courseId}` : "";
  return apiFetch(
    `/instructor/assignments?page=${page}&per_page=${perPage}${courseParam}`,
  );
}

/**
 * Get assignment details for instructor
 */
export interface InstructorAssignmentDetails {
  id: string;
  course_id: string;
  course_name: string;
  title: string;
  description: string;
  instructions?: string;
  max_score: number;
  weight: number;
  due_date: string;
  late_deadline?: string;
  allowed_file_types: string[];
  max_file_size_mb: number;
  max_submission_attempts: number;
  allow_resubmission: boolean;
  status: string;
  submission_count: number;
  graded_count: number;
  pending_count: number;
  created_at: string;
  updated_at: string;
  attachments: Array<{
    id: string;
    filename: string;
    url: string;
    size: number;
  }>;
}

export async function getInstructorAssignment(
  assignmentId: string,
): Promise<{ data: InstructorAssignmentDetails }> {
  return apiFetch(`/instructor/assignments/${assignmentId}`);
}

/**
 * Get submissions for an assignment
 */
export interface InstructorAssignmentSubmission {
  id: string;
  assignment_id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  student_registration: string;
  submission_text?: string;
  file_url?: string;
  status: string;
  submitted_at?: string;
  graded_at?: string;
  score?: number;
  max_score: number;
  feedback?: string;
}

export async function listInstructorAssignmentSubmissions(
  assignmentId: string,
  page = 1,
  perPage = 50,
): Promise<{ data: InstructorAssignmentSubmission[]; total: number }> {
  return apiFetch(
    `/instructor/assignments/${assignmentId}/submissions?page=${page}&per_page=${perPage}`,
  );
}

/**
 * Get students who haven't submitted an assignment
 */
export interface NonSubmitter {
  id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  student_registration: string;
  course_id: string;
  course_name: string;
}

export async function getNonSubmitters(
  assignmentId: string,
): Promise<{ data: NonSubmitter[] }> {
  return apiFetch(`/instructor/assignments/${assignmentId}/non-submitters`);
}

/**
 * Contact non-submitters
 */
export async function contactNonSubmitters(
  assignmentId: string,
  data: {
    subject: string;
    message: string;
    channel: "email" | "sms" | "whatsapp";
  },
): Promise<void> {
  await apiFetch(`/instructor/assignments/${assignmentId}/contact-non-submitters`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get discussions linked to an assignment
 */
export interface InstructorAssignmentDiscussion {
  id: string;
  thread_id: string;
  thread_title: string;
  thread_content: string;
  course_id: string;
  course_name: string;
  author_name: string;
  author_role: string;
  reply_count: number;
  created_at: string;
  is_required: boolean;
}

export async function listInstructorAssignmentDiscussions(
  assignmentId: string,
): Promise<{ data: InstructorAssignmentDiscussion[] }> {
  return apiFetch(`/instructor/assignments/${assignmentId}/discussions`);
}

export interface InstructorAssignmentCreateData {
  course_id: string;
  title: string;
  description: string;
  instructions?: string;
  max_score: number;
  weight: number;
  release_date: string;
  due_date: string;
  late_deadline?: string;
  grace_period_minutes: number;
  late_penalty_per_day: number;
  allowed_file_types: string[];
  max_file_size_mb: number;
  max_submission_attempts: number;
  allow_resubmission: boolean;
  resubmission_deadline?: string;
  plagiarism_check: boolean;
  grade_publish_date?: string;
  is_group_assignment: boolean;
  max_group_size: number;
  auto_open_date?: string;
  auto_close_date?: string;
  is_scheduled: boolean;
  questions: InstructorAssignmentQuestionCreateData[];
}

export interface InstructorAssignmentQuestionCreateData {
  question_text: string;
  question_type: string;
  options?: string[];
  correct_answer?: string;
  points: number;
  order_index: number;
}

export async function createInstructorAssignment(
  data: InstructorAssignmentCreateData,
): Promise<{ data: InstructorAssignment }> {
  return apiFetch("/instructor/assignments", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get discussions linked to an assignment
 */
export interface InstructorAssignmentDiscussion {
  id: string;
  thread_id: string;
  thread_title: string;
  thread_content: string;
  course_id: string;
  course_name: string;
  author_name: string;
  author_role: string;
  reply_count: number;
  created_at: string;
  is_required: boolean;
}

export async function listInstructorAssignmentDiscussions(
  assignmentId: string,
): Promise<{ data: InstructorAssignmentDiscussion[] }> {
  return apiFetch(`/instructor/assignments/${assignmentId}/discussions`);
}