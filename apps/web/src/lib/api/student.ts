// Student API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface StudentCourse {
  id: string;
  code: string;
  name: string;
  title: string;
  description?: string;
  credits: number;
  instructorName: string;
  instructorEmail: string;
  studentCount: number;
  assignmentCount: number;
  discussionCount: number;
  status: string;
  enrolledAt: string;
}

export async function listStudentCourses(
  page = 1,
  perPage = 20,
): Promise<{ data: StudentCourse[]; total: number }> {
  return apiFetch(`/students/courses?page=${page}&per_page=${perPage}`);
}

export async function getStudentCourse(courseId: string): Promise<{
  data: StudentCourse;
}> {
  return apiFetch(`/students/courses/${courseId}`);
}

export interface StudentGrade {
  id: string;
  courseId: string;
  courseName: string;
  courseCode: string;
  assignmentId?: string;
  assignmentTitle?: string;
  examinationId?: string;
  examinationTitle?: string;
  quizId?: string;
  quizTitle?: string;
  score: number;
  maxScore: number;
  letterGrade: string;
  feedback?: string;
  gradedAt?: string;
  published: boolean;
  createdAt: string;
}

export async function listStudentGrades(
  page = 1,
  perPage = 20,
): Promise<{ data: StudentGrade[]; total: number }> {
  return apiFetch(`/students/grades?page=${page}&per_page=${perPage}`);
}

export interface StudentMaterial {
  id: string;
  courseId: string;
  courseName: string;
  title: string;
  description?: string;
  fileName: string;
  filePath: string;
  fileSize: number;
  mimeType: string;
  uploadedAt: string;
}

export async function listStudentMaterials(
  courseId: string,
  page = 1,
  perPage = 20,
): Promise<{ data: StudentMaterial[]; total: number }> {
  return apiFetch(
    `/students/courses/${courseId}/materials?page=${page}&per_page=${perPage}`,
  );
}

export interface StudentAssignment {
  id: string;
  courseId: string;
  courseName: string;
  courseCode: string;
  title: string;
  description?: string;
  maxScore: number;
  weight: number;
  dueDate?: string;
  status: string;
  submittedAt?: string;
  gradedAt?: string;
  score?: number;
  feedback?: string;
  submissionFileUrl?: string;
}

export async function listStudentAssignments(
  courseId?: string,
  page = 1,
  perPage = 20,
): Promise<{ data: StudentAssignment[]; total: number }> {
  const courseParam = courseId ? `&course_id=${courseId}` : "";
  return apiFetch(
    `/students/assignments?page=${page}&per_page=${perPage}${courseParam}`,
  );
}

export async function submitAssignment(
  assignmentId: string,
  data: { submissionText?: string; fileUrl?: string },
): Promise<void> {
  await apiFetch(`/students/assignments/${assignmentId}/submit`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export interface StudentDiscussionThread {
  id: string;
  courseId: string;
  courseName: string;
  authorId: string;
  authorName: string;
  authorRole: string;
  title: string;
  content?: string;
  isPinned: boolean;
  isLocked: boolean;
  isResolved: boolean;
  viewCount: number;
  replyCount: number;
  lastPostAt?: string;
  createdAt: string;
  updatedAt: string;
}

export async function listStudentDiscussionThreads(
  courseId?: string,
  page = 1,
  perPage = 20,
): Promise<{ data: StudentDiscussionThread[]; total: number }> {
  const courseParam = courseId ? `&course_id=${courseId}` : "";
  return apiFetch(
    `/students/discussions/threads?page=${page}&per_page=${perPage}${courseParam}`,
  );
}

export async function createDiscussionThread(
  data: {
    courseId: string;
    title: string;
    content?: string;
    isAnonymousAllowed?: boolean;
  },
): Promise<{ data: StudentDiscussionThread }> {
  return apiFetch("/students/discussions/threads", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export interface StudentDiscussionPost {
  id: string;
  threadId: string;
  authorId: string;
  authorName: string;
  authorRole: string;
  content: string;
  parentId?: string;
  likeCount: number;
  replyCount: number;
  isEdited: boolean;
  editedAt?: string;
  createdAt: string;
  updatedAt: string;
}

export async function listDiscussionPosts(
  threadId: string,
  page = 1,
  perPage = 20,
): Promise<{ data: StudentDiscussionPost[]; total: number }> {
  return apiFetch(
    `/students/discussions/threads/${threadId}/posts?page=${page}&per_page=${perPage}`,
  );
}

export async function createDiscussionPost(
  threadId: string,
  data: {
    content: string;
    parentId?: string;
    mediaAttachments?: Array<{
      mediaType: "image" | "video" | "audio" | "document";
      url: string;
      filename: string;
      sizeBytes: number;
      durationSeconds?: number;
      thumbnailUrl?: string;
    }>;
  },
): Promise<{ data: StudentDiscussionPost }> {
  return apiFetch(
    `/students/discussions/threads/${threadId}/posts`,
    {
      method: "POST",
      body: JSON.stringify(data),
    },
  );
}

// Enrollment application functions
export interface StudentApplicationStatus {
  id: string;
  course_id: string;
  course_name: string;
  enrollment_type: "Free" | "Paid";
  status: string;
  payment_reference?: string;
  payment_deadline?: string;
  applied_at: string;
  reviewed_at?: string;
}

export interface StudentPaymentVerifyData {
  application_id: string;
  payment_reference: string;
  payment_status: string;
  payment_gateway: string;
  amount: number;
}

export interface StudentSetPasswordData {
  student_id: string;
  username: string;
  temporary_password: string;
  new_password: string;
}

/**
 * Get student's application status for a course
 */
export async function getStudentApplicationStatus(courseId: string): Promise<{ data: StudentApplicationStatus | null }> {
  return apiFetch(`/enrollment-applications/student/applications/course/${courseId}`);
}

/**
 * Verify payment (payment gateway callback)
 */
export async function studentVerifyPayment(
  data: StudentPaymentVerifyData,
): Promise<{ data: any }> {
  return apiFetch("/enrollment-applications/student/payment/verify", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Set password after payment
 */
export async function studentSetPassword(
  data: StudentSetPasswordData,
): Promise<{ data: string }> {
  return apiFetch("/enrollment-applications/student/password/set", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

/**
 * Get announcements for a course
 */
export interface StudentAnnouncement {
  id: string;
  course_id: string;
  course_name: string;
  title: string;
  content: string;
  is_published: boolean;
  published_at?: string;
  created_at: string;
  updated_at: string;
}

export async function listStudentAnnouncements(
  courseId?: string,
  page = 1,
  perPage = 20,
): Promise<{ data: StudentAnnouncement[]; total: number }> {
  const courseParam = courseId ? `&course_id=${courseId}` : "";
  return apiFetch(`/students/announcements?page=${page}&per_page=${perPage}${courseParam}`);
}

/**
 * Get notifications for the current student
 */
export interface StudentNotification {
  id: string;
  user_id: string;
  title: string;
  message: string;
  type: string;
  is_read: boolean;
  related_entity_type?: string;
  related_entity_id?: string;
  created_at: string;
}

export async function listStudentNotifications(
  page = 1,
  perPage = 20,
): Promise<{ data: StudentNotification[]; total: number }> {
  return apiFetch(`/students/notifications?page=${page}&per_page=${perPage}`);
}

export async function markNotificationAsRead(
  notificationId: string,
): Promise<void> {
  await apiFetch(`/students/notifications/${notificationId}/read`, {
    method: "PUT",
  });
}

export async function markAllNotificationsAsRead(): Promise<void> {
  await apiFetch('/students/notifications/read-all', {
    method: "PUT",
  });
}

export async function getUnreadNotificationCount(): Promise<{ count: number }> {
  return apiFetch('/students/notifications/unread-count');
}

/**
 * Set password after payment
 */
export async function studentSetPassword(
  data: StudentSetPasswordData,
): Promise<{ data: string }> {
  return apiFetch("/enrollment-applications/student/password/set", {
    method: "POST",
    body: JSON.stringify(data),
  });
}
