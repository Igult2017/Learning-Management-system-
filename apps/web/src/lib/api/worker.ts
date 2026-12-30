// Worker API types and functions for the college LMS API.
import { apiFetch } from "./client";

export interface Worker {
  id: string;
  user_id: string;
  employee_number: string;
  email: string;
  first_name: string;
  last_name: string;
  phone?: string;
  status: string;
  department_id?: string;
  role_title?: string;
  hire_date: string;
}

export interface WorkerDashboard {
  worker_id: string;
  worker_name: string;
  department?: string;
  role_title?: string;
  assigned_tasks: WorkerTask[];
  upcoming_schedule: WorkerScheduleItem[];
  stats: {
    total_tasks: number;
    completed_tasks: number;
    pending_tasks: number;
    upcoming_shifts: number;
  };
}

export interface WorkerTask {
  id: string;
  title: string;
  description?: string;
  status: "pending" | "in_progress" | "completed" | "cancelled";
  priority: "low" | "medium" | "high" | "urgent";
  assigned_at: string;
  due_date?: string;
  completed_at?: string;
  related_entity_type?: string;
  related_entity_id?: string;
}

export interface WorkerScheduleItem {
  id: string;
  title: string;
  type: "shift" | "meeting" | "training" | "other";
  start_time: string;
  end_time: string;
  location?: string;
  description?: string;
}

export interface WorkerProfile {
  id: string;
  user_id: string;
  employee_number: string;
  email: string;
  first_name: string;
  last_name: string;
  phone?: string;
  status: string;
  department_id?: string;
  department_name?: string;
  role_title?: string;
  hire_date: string;
  address?: string;
  emergency_contact?: string;
  emergency_phone?: string;
}

export interface WorkerTaskUpdateData {
  status?: "pending" | "in_progress" | "completed" | "cancelled";
  notes?: string;
}

/**
 * Get worker dashboard data
 */
export async function getWorkerDashboard(): Promise<WorkerDashboard> {
  return apiFetch('/worker/dashboard');
}

/**
 * Get worker profile
 */
export async function getWorkerProfile(): Promise<WorkerProfile> {
  return apiFetch('/worker/profile');
}

/**
 * Update worker profile
 */
export async function updateWorkerProfile(
  data: Partial<WorkerProfile>,
): Promise<{ data: WorkerProfile }> {
  return apiFetch('/worker/profile', {
    method: 'PUT',
    body: JSON.stringify(data),
  });
}

/**
 * Get worker tasks
 */
export async function listWorkerTasks(
  page = 1,
  perPage = 20,
  status?: string,
): Promise<{ data: WorkerTask[]; total: number }> {
  const params = new URLSearchParams({
    page: String(page),
    per_page: String(perPage),
    ...(status ? { status } : {}),
  });
  return apiFetch(`/worker/tasks?${params}`);
}

/**
 * Update task status
 */
export async function updateWorkerTask(
  taskId: string,
  data: WorkerTaskUpdateData,
): Promise<{ data: WorkerTask }> {
  return apiFetch(`/worker/tasks/${taskId}`, {
    method: 'PUT',
    body: JSON.stringify(data),
  });
}

/**
 * Get worker schedule
 */
export async function listWorkerSchedule(
  startDate?: string,
  endDate?: string,
): Promise<{ data: WorkerScheduleItem[]; total: number }> {
  const params = new URLSearchParams({
    ...(startDate ? { start_date: startDate } : {}),
    ...(endDate ? { end_date: endDate } : {}),
  });
  return apiFetch(`/worker/schedule?${params}`);
}

/**
 * Get worker notifications
 */
export async function listWorkerNotifications(
  page = 1,
  perPage = 20,
): Promise<{ data: any[]; total: number }> {
  return apiFetch(`/worker/notifications?page=${page}&per_page=${perPage}`);
}