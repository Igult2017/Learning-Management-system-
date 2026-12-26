// Parent API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface ParentStudent {
  id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  registration_number: string;
  program_name?: string;
  course_name?: string;
  status: string;
}

export interface ParentChild {
  id: string;
  name: string;
  email: string;
  registration_number: string;
  program?: string;
  status: string;
  outstanding_balance: number;
  courses: Array<{
    id: string;
    name: string;
    code: string;
    grade?: string;
    score?: number;
    max_score?: number;
  }>;
}

export interface ParentDashboard {
  parent_id: string;
  parent_name: string;
  children: ParentChild[];
  total_outstanding_balance: number;
  currency: string;
}

export interface ParentInvoice {
  id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  course_id?: string;
  course_name?: string;
  amount: number;
  status: string;
  due_date?: string;
  paid_at?: string;
}

export interface ParentGrade {
  student_id: string;
  student_name: string;
  course_id: string;
  course_name: string;
  course_code: string;
  assignment_title?: string;
  examination_title?: string;
  grade: string;
  score: number;
  max_score: number;
  graded_at?: string;
}

export interface ParentCreateData {
  email: string;
  password: string;
  first_name: string;
  last_name: string;
  phone?: string;
  linked_children?: string[];
}

/**
 * Get parent dashboard data
 */
export async function getParentDashboard(): Promise<ParentDashboard> {
  return apiFetch('/parents/dashboard');
}

/**
 * Get parent's children
 */
export async function listParentChildren(): Promise<{ data: ParentChild[]; total: number }> {
  return apiFetch('/parents/children');
}

/**
 * Get parent invoices
 */
export async function listParentInvoices(
  page = 1,
  perPage = 20,
): Promise<{ data: ParentInvoice[]; total: number }> {
  return apiFetch(`/parents/invoices?page=${page}&per_page=${perPage}`);
}

/**
 * Get parent grades for all children
 */
export async function listParentGrades(
  page = 1,
  perPage = 20,
): Promise<{ data: ParentGrade[]; total: number }> {
  return apiFetch(`/parents/grades?page=${page}&per_page=${perPage}`);
}

/**
 * Create parent account (admin only)
 */
export async function createParent(
  data: ParentCreateData,
): Promise<{ data: any }> {
  return apiFetch('/admin/parents', {
    method: 'POST',
    body: JSON.stringify(data),
  });
}
