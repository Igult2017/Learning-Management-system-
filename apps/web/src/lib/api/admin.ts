// Admin API types and functions for the college LMS API.
import { apiFetch } from "./client";

// Admin stats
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

export async function getAdminStats(): Promise<AdminStats> {
  return apiFetch("/admin/stats");
}

// Users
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

export async function listUsers(
  page = 1,
  perPage = 20,
): Promise<{ data: User[]; total: number }> {
  return apiFetch(`/admin/users?page=${page}&per_page=${perPage}`);
}

// Students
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

// Instructors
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

// Parents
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

// Departments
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

// Courses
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
  course_type: 'class' | 'grade' | 'course';
  course_level?: string;
}

export async function listCourses(
  page = 1,
  perPage = 20,
): Promise<{ data: CourseData[]; total: number }> {
  return apiFetch(`/admin/courses?page=${page}&per_page=${perPage}`);
}

export async function getCourse(id: string): Promise<{ data: CourseData }> {
  return apiFetch(`/admin/courses/${id}`);
}

export async function createCourse(
  data: CourseCreateData,
): Promise<{ data: CourseData }> {
  return apiFetch("/admin/courses", {
    method: "POST",
    body: JSON.stringify(data),
  });
}

// Academic Years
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

// Semesters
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

// Fee Structures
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

// Invoices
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

// Payments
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

// Receipts
export interface Receipt {
  id: string;
  payment_id: string;
  receipt_number: string;
  amount: number;
  issued_at: string;
}

export async function listReceipts(
  page = 1,
  perPage = 20,
): Promise<{ data: Receipt[]; total: number }> {
  return apiFetch(`/admin/receipts?page=${page}&per_page=${perPage}`);
}

// Announcements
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

// Message Templates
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

// Communication History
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

export interface AdminManualEnrollmentRequest {
  student_id: string;
  course_id: string;
  semester_id?: string;
  enrollment_type: "Free" | "Paid";
  send_credentials: boolean;
  send_via_email: boolean;
  send_via_whatsapp: boolean;
  payment_verified: boolean;
  payment_amount?: number;
  payment_reference?: string;
  notes?: string;
}

export interface AdminManualEnrollmentResponse {
  enrollment_id: string;
  username: string;
  temporary_password: string;
  email_sent: boolean;
  whatsapp_sent: boolean;
  credentials_generated: boolean;
}

export async function adminManualEnroll(
  data: AdminManualEnrollmentRequest,
): Promise<{ data: AdminManualEnrollmentResponse }> {
  return apiFetch("/admin/enrollment-applications/admin/manual-enroll", {
    method: "POST",
    body: JSON.stringify(data),
  });
}
