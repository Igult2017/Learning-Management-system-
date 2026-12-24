// Typed client for the college LMS API.
//
// All requests go through the /backend/* Next.js rewrite, which forwards to the
// Rust API under /api/v1/*. The API authenticates with a Bearer JWT, so the
// access token is kept in localStorage and attached automatically. On a 401 we
// try a single refresh with the refresh token before failing.

export type UserRole =
  "SystemAdmin" | "Lecturer" | "Student" | "FinanceOfficer";

export interface Me {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  role: UserRole;
  status: string;
  email_verified: boolean;
}

export interface AuthResponse {
  user: Me;
  access_token: string;
  refresh_token: string;
  expires_in: number;
}

export interface Notification {
  id: string;
  user_id: string;
  notification_type: string;
  title: string;
  message: string;
  reference_id: string | null;
  reference_type: string | null;
  is_read: boolean;
  read_at: string | null;
  created_at: string;
}

export interface CourseAnnouncement {
  id: string;
  course_id: string;
  author_id: string;
  title: string;
  content: string;
  is_published: boolean;
  published_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface StoredFile {
  id: string;
  file_name: string;
  file_path: string;
  file_size: number;
  file_type: string;
  mime_type: string;
  uploaded_by: string;
  reference_id: string | null;
  reference_type: string | null;
  is_public: boolean;
  checksum: string;
  created_at: string;
  updated_at: string;
}

export interface Paginated<T> {
  items: T[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}

export interface Deadline {
  id: string;
  title: string;
  description: string;
  deadline_type: string;
  course_name: string;
  due_date: string;
  is_active: boolean;
}

const ACCESS_KEY = "lms_access_token";
const REFRESH_KEY = "lms_refresh_token";
const USER_KEY = "lms_user";

export const tokenStore = {
  get access(): string | null {
    if (typeof window === "undefined") return null;
    return window.localStorage.getItem(ACCESS_KEY);
  },
  set access(value: string | null) {
    if (typeof window === "undefined") return;
    if (value) window.localStorage.setItem(ACCESS_KEY, value);
    else window.localStorage.removeItem(ACCESS_KEY);
  },
  get refresh(): string | null {
    if (typeof window === "undefined") return null;
    return window.localStorage.getItem(REFRESH_KEY);
  },
  set refresh(value: string | null) {
    if (typeof window === "undefined") return;
    if (value) window.localStorage.setItem(REFRESH_KEY, value);
    else window.localStorage.removeItem(REFRESH_KEY);
  },
  get user(): Me | null {
    if (typeof window === "undefined") return null;
    const raw = window.localStorage.getItem(USER_KEY);
    if (!raw) return null;
    try {
      return JSON.parse(raw) as Me;
    } catch {
      return null;
    }
  },
  set user(value: Me | null) {
    if (typeof window === "undefined") return;
    if (value) window.localStorage.setItem(USER_KEY, JSON.stringify(value));
    else window.localStorage.removeItem(USER_KEY);
  },
  clear() {
    if (typeof window === "undefined") return;
    window.localStorage.removeItem(ACCESS_KEY);
    window.localStorage.removeItem(REFRESH_KEY);
    window.localStorage.removeItem(USER_KEY);
  },
};

export function decodeJwtPayload<T = Record<string, unknown>>(
  token: string,
): T | null {
  try {
    const part = token.split(".")[1];
    if (!part) return null;
    const base64 = part.replace(/-/g, "+").replace(/_/g, "/");
    const padded = base64.padEnd(
      base64.length + ((4 - (base64.length % 4)) % 4),
      "=",
    );
    const binary = atob(padded);
    const bytes = Uint8Array.from(binary, (c) => c.charCodeAt(0));
    return JSON.parse(new TextDecoder().decode(bytes)) as T;
  } catch {
    return null;
  }
}

export function jwtSubject(token: string): string | null {
  const payload = decodeJwtPayload<{ sub?: string }>(token);
  return payload?.sub ?? null;
}

async function rawFetch(
  path: string,
  init: RequestInit,
  useAuth: boolean,
): Promise<Response> {
  const headers = new Headers(init.headers);
  if (init.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }
  if (useAuth) {
    const token = tokenStore.access;
    if (token) headers.set("Authorization", `Bearer ${token}`);
  }
  return fetch(`/backend${path}`, { ...init, headers });
}

async function refreshAccessToken(): Promise<boolean> {
  const refresh = tokenStore.refresh;
  if (!refresh) return false;
  try {
    const res = await fetch("/backend/auth/refresh", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ refresh_token: refresh }),
    });
    if (!res.ok) return false;
    const body = (await res.json()) as { data: AuthResponse };
    tokenStore.access = body.data.access_token;
    tokenStore.refresh = body.data.refresh_token;
    tokenStore.user = body.data.user;
    return true;
  } catch {
    return false;
  }
}

export async function apiFetch<T>(
  path: string,
  init: RequestInit = {},
): Promise<T> {
  const send = (useAuth: boolean) => rawFetch(path, init, useAuth);
  let res = await send(true);
  if (res.status === 401 && (await refreshAccessToken())) {
    res = await send(true);
  }
  if (!res.ok) {
    const message = await res.text().catch(() => "");
    throw new Error(message || `Request failed (${res.status})`);
  }
  return (await res.json()) as T;
}

export interface AuthResult {
  data: AuthResponse;
}

export async function login(
  email: string,
  password: string,
): Promise<AuthResponse> {
  const body = JSON.stringify({ email, password, remember_me: true });
  const res = await fetch("/backend/auth/login", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body,
  });
  if (!res.ok) {
    const message = await res.text().catch(() => "");
    throw new Error(message || "Login failed");
  }
  const parsed = (await res.json()) as AuthResult;
  tokenStore.access = parsed.data.access_token;
  tokenStore.refresh = parsed.data.refresh_token;
  tokenStore.user = parsed.data.user;
  return parsed.data;
}

export async function logout(): Promise<void> {
  try {
    await apiFetch("/auth/logout", { method: "POST" });
  } catch {
    // Best effort; clear local state regardless.
  }
  tokenStore.clear();
}

export async function listNotifications(
  page = 1,
  perPage = 20,
): Promise<Paginated<Notification>> {
  return apiFetch<Paginated<Notification>>(
    `/notifications?page=${page}&per_page=${perPage}`,
  );
}

export async function unreadCount(): Promise<number> {
  const token = tokenStore.access;
  const subject = token ? jwtSubject(token) : null;
  if (!subject) return 0;
  const res = await rawFetch(
    `/notifications/unread-count/${subject}`,
    {},
    true,
  );
  if (!res.ok) return 0;
  const body = (await res.json()) as { data: number };
  return typeof body.data === "number" ? body.data : 0;
}

export async function markNotificationRead(id: string): Promise<void> {
  await apiFetch(`/notifications/${id}/read`, { method: "PUT" });
}

export async function markAllNotificationsRead(): Promise<void> {
  await apiFetch("/notifications/read-all", { method: "PUT" });
}

export async function listAnnouncements(
  page = 1,
  perPage = 20,
): Promise<Paginated<CourseAnnouncement>> {
  return apiFetch<Paginated<CourseAnnouncement>>(
    `/announcements?page=${page}&per_page=${perPage}&filters.is_published=true`,
  );
}

export async function listFiles(
  page = 1,
  perPage = 20,
): Promise<Paginated<StoredFile>> {
  return apiFetch<Paginated<StoredFile>>(
    `/files?page=${page}&per_page=${perPage}`,
  );
}

export async function fileDownloadUrl(id: string): Promise<string> {
  const res = await apiFetch<{ data: string }>(`/files/${id}/download`);
  return res.data;
}

export async function listUpcomingDeadlines(
  studentId: string,
): Promise<Deadline[]> {
  const res = await apiFetch<{ data: Deadline[] }>(
    `/deadlines/upcoming/${studentId}`,
  );
  return res.data;
}

export interface CourseCreateData {
  title: string;
  code: string;
  description: string;
  credits: number;
  course_book: string;
  syllabus: string;
  course_outline: string;
  requirements: string;
  pass_points: number;
  materials: string[];
}

export interface LessonCreateData {
  title: string;
  content: string;
  introduction: string;
  notes: string;
  examples: string;
  resources: string[];
  youtube_urls: string[];
  article_urls: string[];
  book_references: string[];
}

export interface StudentAttendance {
  id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  participated: boolean;
  participation_points: number;
  missed_points: number;
  notified: boolean;
}

export interface AttendanceRecord {
  course_id: string;
  date: string;
  students: StudentAttendance[];
}

export async function createCourse(
  data: CourseCreateData,
): Promise<{ data: { id: string } }> {
  return apiFetch("/courses", { method: "POST", body: JSON.stringify(data) });
}

export async function createLesson(
  courseId: string,
  data: LessonCreateData,
): Promise<{ data: { id: string } }> {
  return apiFetch(`/courses/${courseId}/lessons`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getAttendance(
  courseId: string,
  date: string,
): Promise<AttendanceRecord> {
  return apiFetch(`/courses/${courseId}/attendance?date=${date}`);
}

export async function markAttendance(
  courseId: string,
  data: { date: string; student_id: string; participated: boolean },
): Promise<void> {
  await apiFetch(`/courses/${courseId}/attendance`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function notifyMissedStudents(
  courseId: string,
  date: string,
): Promise<void> {
  await apiFetch(`/courses/${courseId}/attendance/notify-missed`, {
    method: "POST",
    body: JSON.stringify({ date }),
  });
}

// ============================================================================
// Admin API Types
// ============================================================================

export interface AdminStats {
  totalUsers: number;
  totalStudents: number;
  totalInstructors: number;
  totalParents: number;
  totalCourses: number;
  totalClasses: number;
  totalDepartments: number;
  feeCollection: number;
  outstandingBalances: number;
}

export interface User {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  role: string;
  status: string;
  phone?: string;
  created_at: string;
}

export interface Student {
  id: string;
  user_id: string;
  registration_number: string;
  email: string;
  first_name: string;
  last_name: string;
  status: string;
  program_id?: string;
  semester_id?: string;
  created_at: string;
}

export interface StudentCreateData {
  email: string;
  password: string;
  first_name: string;
  last_name: string;
  phone?: string;
  registration_number: string;
  program_id?: string;
  semester_id?: string;
}

export interface Instructor {
  id: string;
  user_id: string;
  employee_number: string;
  email: string;
  first_name: string;
  last_name: string;
  status: string;
  department_id?: string;
  academic_title?: string;
  created_at: string;
}

export interface InstructorCreateData {
  email: string;
  password: string;
  first_name: string;
  last_name: string;
  phone?: string;
  employee_number: string;
  department_id?: string;
  academic_title?: string;
}

export interface Parent {
  id: string;
  user_id: string;
  email: string;
  first_name: string;
  last_name: string;
  status: string;
  phone?: string;
  created_at: string;
  linked_children?: string[];
}

export interface ParentCreateData {
  email: string;
  password: string;
  first_name: string;
  last_name: string;
  phone?: string;
  linked_children?: string[];
}

export interface Department {
  id: string;
  name: string;
  code: string;
  head_id?: string;
  created_at: string;
}

export interface DepartmentCreateData {
  name: string;
  code: string;
  head_id?: string;
}

export interface CourseData {
  id: string;
  code: string;
  name: string;
  title: string;
  description?: string;
  credits: number;
  program_id?: string;
  department_id?: string;
  status: string;
  created_at: string;
}

export interface CourseCreateData {
  title: string;
  code: string;
  description: string;
  credits: number;
  course_book: string;
  syllabus: string;
  course_outline: string;
  requirements: string;
  pass_points: number;
  materials: string[];
}

export interface AcademicYear {
  id: string;
  name: string;
  start_date: string;
  end_date: string;
  status: string;
  created_at: string;
}

export interface AcademicYearCreateData {
  name: string;
  start_date: string;
  end_date: string;
  status: string;
}

export interface Semester {
  id: string;
  name: string;
  academic_year_id: string;
  semester_type: string;
  start_date: string;
  end_date: string;
  status: string;
  created_at: string;
}

export interface SemesterCreateData {
  name: string;
  academic_year_id: string;
  semester_type: string;
  start_date: string;
  end_date: string;
  status: string;
}

export interface FeeStructure {
  id: string;
  program_id?: string;
  fee_type: string;
  amount: number;
  currency: string;
  academic_year_id?: string;
  created_at: string;
}

export interface FeeStructureCreateData {
  program_id?: string;
  fee_type: string;
  amount: number;
  currency: string;
  academic_year_id?: string;
}

export interface Invoice {
  id: string;
  student_account_id: string;
  amount: number;
  status: string;
  due_date?: string;
  created_at: string;
}

export interface InvoiceCreateData {
  student_account_id: string;
  amount: number;
  due_date: string;
}

export interface Payment {
  id: string;
  invoice_id: string;
  amount: number;
  method: string;
  paid_at: string;
  created_at: string;
}

export interface PaymentCreateData {
  invoice_id: string;
  amount: number;
  method: string;
}

export interface Receipt {
  id: string;
  payment_id: string;
  receipt_number: string;
  amount: number;
  issued_at: string;
}

export interface Announcement {
  id: string;
  course_id?: string;
  author_id: string;
  title: string;
  content: string;
  is_published: boolean;
  published_at?: string;
  created_at: string;
}

export interface AnnouncementCreateData {
  course_id?: string;
  title: string;
  content: string;
  is_published: boolean;
}

export interface MessageTemplate {
  id: string;
  name: string;
  subject: string;
  body: string;
  type: "email" | "sms" | "whatsapp";
  created_at: string;
}

export interface MessageTemplateCreateData {
  name: string;
  subject: string;
  body: string;
  type: "email" | "sms" | "whatsapp";
}

export interface CommunicationHistory {
  id: string;
  recipient_type: string;
  recipient_id?: string;
  subject: string;
  message: string;
  channel: "email" | "sms" | "whatsapp";
  sent_at: string;
  status: string;
}

// ============================================================================
// Student API Types
// ============================================================================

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

// ============================================================================
// Student API Functions
// ============================================================================

export async function listStudentCourses(
  page = 1,
  perPage = 20,
): Promise<{ data: StudentCourse[]; total: number }> {
  return apiFetch(`/students/courses?page=${page}&per_page=${perPage}`);
}

export async function getStudentCourse(
  courseId: string,
): Promise<{ data: StudentCourse }> {
  return apiFetch(`/students/courses/${courseId}`);
}

export async function listStudentGrades(
  page = 1,
  perPage = 20,
): Promise<{ data: StudentGrade[]; total: number }> {
  return apiFetch(`/students/grades?page=${page}&per_page=${perPage}`);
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

export async function createDiscussionThread(data: {
  courseId: string;
  title: string;
  content?: string;
  isAnonymousAllowed?: boolean;
}): Promise<{ data: StudentDiscussionThread }> {
  return apiFetch("/students/discussions/threads", {
    method: "POST",
    body: JSON.stringify(data),
  });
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
  },
): Promise<{ data: StudentDiscussionPost }> {
  return apiFetch(`/students/discussions/threads/${threadId}/posts`, {
    method: "POST",
    body: JSON.stringify(data),
  });
}

// ============================================================================
// Instructor API Functions
// ============================================================================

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
}

export async function listInstructorCourses(
  page = 1,
  perPage = 20,
): Promise<{ data: InstructorCourse[]; total: number }> {
  return apiFetch(`/instructors/courses?page=${page}&per_page=${perPage}`);
}

// ============================================================================
// Admin API Functions
// ============================================================================

export async function getAdminStats(): Promise<AdminStats> {
  return apiFetch("/admin/stats");
}

export async function listUsers(
  page = 1,
  perPage = 20,
): Promise<{ data: User[]; total: number }> {
  return apiFetch(`/admin/users?page=${page}&per_page=${perPage}`);
}

export async function listStudents(
  page = 1,
  perPage = 20,
): Promise<{ data: Student[]; total: number }> {
  return apiFetch(`/admin/students?page=${page}&per_page=${perPage}`);
}

export async function createStudent(
  data: StudentCreateData,
): Promise<{ data: Student }> {
  return apiFetch("/admin/students", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getStudent(id: string): Promise<{ data: Student }> {
  return apiFetch(`/admin/students/${id}`);
}

export async function updateStudentStatus(
  id: string,
  status: string,
): Promise<void> {
  await apiFetch(`/admin/students/${id}/status`, {
    method: "PUT",
    body: JSON.stringify({ status }),
  });
}

export async function listInstructors(
  page = 1,
  perPage = 20,
): Promise<{ data: Instructor[]; total: number }> {
  return apiFetch(`/admin/instructors?page=${page}&per_page=${perPage}`);
}

export async function createInstructor(
  data: InstructorCreateData,
): Promise<{ data: Instructor }> {
  return apiFetch("/admin/instructors", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getInstructor(id: string): Promise<{ data: Instructor }> {
  return apiFetch(`/admin/instructors/${id}`);
}

export async function updateInstructorStatus(
  id: string,
  status: string,
): Promise<void> {
  await apiFetch(`/admin/instructors/${id}/status`, {
    method: "PUT",
    body: JSON.stringify({ status }),
  });
}

export async function listParents(
  page = 1,
  perPage = 20,
): Promise<{ data: Parent[]; total: number }> {
  return apiFetch(`/admin/parents?page=${page}&per_page=${perPage}`);
}

export async function createParent(
  data: ParentCreateData,
): Promise<{ data: Parent }> {
  return apiFetch("/admin/parents", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function getParent(id: string): Promise<{ data: Parent }> {
  return apiFetch(`/admin/parents/${id}`);
}

export async function listDepartments(
  page = 1,
  perPage = 20,
): Promise<{ data: Department[]; total: number }> {
  return apiFetch(`/admin/departments?page=${page}&per_page=${perPage}`);
}

export async function createDepartment(
  data: DepartmentCreateData,
): Promise<{ data: Department }> {
  return apiFetch("/admin/departments", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listCourses(
  page = 1,
  perPage = 20,
): Promise<{ data: CourseData[]; total: number }> {
  return apiFetch(`/admin/courses?page=${page}&per_page=${perPage}`);
}

export async function createCourse(
  data: CourseCreateData,
): Promise<{ data: CourseData }> {
  return apiFetch("/admin/courses", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listAcademicYears(
  page = 1,
  perPage = 20,
): Promise<{ data: AcademicYear[]; total: number }> {
  return apiFetch(`/admin/academic-years?page=${page}&per_page=${perPage}`);
}

export async function createAcademicYear(
  data: AcademicYearCreateData,
): Promise<{ data: AcademicYear }> {
  return apiFetch("/admin/academic-years", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listSemesters(
  page = 1,
  perPage = 20,
): Promise<{ data: Semester[]; total: number }> {
  return apiFetch(`/admin/semesters?page=${page}&per_page=${perPage}`);
}

export async function createSemester(
  data: SemesterCreateData,
): Promise<{ data: Semester }> {
  return apiFetch("/admin/semesters", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listFeeStructures(
  page = 1,
  perPage = 20,
): Promise<{ data: FeeStructure[]; total: number }> {
  return apiFetch(`/admin/fee-structures?page=${page}&per_page=${perPage}`);
}

export async function createFeeStructure(
  data: FeeStructureCreateData,
): Promise<{ data: FeeStructure }> {
  return apiFetch("/admin/fee-structures", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listInvoices(
  page = 1,
  perPage = 20,
): Promise<{ data: Invoice[]; total: number }> {
  return apiFetch(`/admin/invoices?page=${page}&per_page=${perPage}`);
}

export async function createInvoice(
  data: InvoiceCreateData,
): Promise<{ data: Invoice }> {
  return apiFetch("/admin/invoices", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listPayments(
  page = 1,
  perPage = 20,
): Promise<{ data: Payment[]; total: number }> {
  return apiFetch(`/admin/payments?page=${page}&per_page=${perPage}`);
}

export async function createPayment(
  data: PaymentCreateData,
): Promise<{ data: Payment }> {
  return apiFetch("/admin/payments", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listReceipts(
  page = 1,
  perPage = 20,
): Promise<{ data: Receipt[]; total: number }> {
  return apiFetch(`/admin/receipts?page=${page}&per_page=${perPage}`);
}

export async function listAnnouncements(
  page = 1,
  perPage = 20,
): Promise<{ data: Announcement[]; total: number }> {
  return apiFetch(`/admin/announcements?page=${page}&per_page=${perPage}`);
}

export async function createAnnouncement(
  data: AnnouncementCreateData,
): Promise<{ data: Announcement }> {
  return apiFetch("/admin/announcements", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listMessageTemplates(
  page = 1,
  perPage = 20,
): Promise<{ data: MessageTemplate[]; total: number }> {
  return apiFetch(`/admin/message-templates?page=${page}&per_page=${perPage}`);
}

export async function createMessageTemplate(
  data: MessageTemplateCreateData,
): Promise<{ data: MessageTemplate }> {
  return apiFetch("/admin/message-templates", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

export async function listCommunicationHistory(
  page = 1,
  perPage = 20,
): Promise<{ data: CommunicationHistory[]; total: number }> {
  return apiFetch(
    `/admin/communication-history?page=${page}&per_page=${perPage}`,
  );
}

export async function sendCommunication(data: {
  recipient_type: string;
  recipient_id?: string;
  subject: string;
  message: string;
  channel: "email" | "sms" | "whatsapp";
}): Promise<void> {
  await apiFetch("/admin/communication/send", {
    method: "POST",
    body: JSON.stringify(data),
  });
}
