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