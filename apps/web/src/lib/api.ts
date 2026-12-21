// Typed client for the college LMS API.
//
// All requests go through the /backend/* Next.js rewrite, which forwards to the
// Rust API under /api/v1/*. The API authenticates with a Bearer JWT, so the
// access token is kept in localStorage and attached automatically. On a 401 we
// try a single refresh with the refresh token before failing.

export type UserRole = 'SystemAdmin' | 'Lecturer' | 'Student' | 'FinanceOfficer';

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

const ACCESS_KEY = 'lms_access_token';
const REFRESH_KEY = 'lms_refresh_token';
const USER_KEY = 'lms_user';

export const tokenStore = {
  get access(): string | null {
    if (typeof window === 'undefined') return null;
    return window.localStorage.getItem(ACCESS_KEY);
  },
  set access(value: string | null) {
    if (typeof window === 'undefined') return;
    if (value) window.localStorage.setItem(ACCESS_KEY, value);
    else window.localStorage.removeItem(ACCESS_KEY);
  },
  get refresh(): string | null {
    if (typeof window === 'undefined') return null;
    return window.localStorage.getItem(REFRESH_KEY);
  },
  set refresh(value: string | null) {
    if (typeof window === 'undefined') return;
    if (value) window.localStorage.setItem(REFRESH_KEY, value);
    else window.localStorage.removeItem(REFRESH_KEY);
  },
  get user(): Me | null {
    if (typeof window === 'undefined') return null;
    const raw = window.localStorage.getItem(USER_KEY);
    if (!raw) return null;
    try {
      return JSON.parse(raw) as Me;
    } catch {
      return null;
    }
  },
  set user(value: Me | null) {
    if (typeof window === 'undefined') return;
    if (value) window.localStorage.setItem(USER_KEY, JSON.stringify(value));
    else window.localStorage.removeItem(USER_KEY);
  },
  clear() {
    if (typeof window === 'undefined') return;
    window.localStorage.removeItem(ACCESS_KEY);
    window.localStorage.removeItem(REFRESH_KEY);
    window.localStorage.removeItem(USER_KEY);
  },
};

export function decodeJwtPayload<T = Record<string, unknown>>(token: string): T | null {
  try {
    const part = token.split('.')[1];
    if (!part) return null;
    const base64 = part.replace(/-/g, '+').replace(/_/g, '/');
    const padded = base64.padEnd(base64.length + ((4 - (base64.length % 4)) % 4), '=');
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

async function rawFetch(path: string, init: RequestInit, useAuth: boolean): Promise<Response> {
  const headers = new Headers(init.headers);
  if (init.body && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json');
  }
  if (useAuth) {
    const token = tokenStore.access;
    if (token) headers.set('Authorization', `Bearer ${token}`);
  }
  return fetch(`/backend${path}`, { ...init, headers });
}

async function refreshAccessToken(): Promise<boolean> {
  const refresh = tokenStore.refresh;
  if (!refresh) return false;
  try {
    const res = await fetch('/backend/auth/refresh', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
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

export async function apiFetch<T>(path: string, init: RequestInit = {}): Promise<T> {
  const send = (useAuth: boolean) => rawFetch(path, init, useAuth);
  let res = await send(true);
  if (res.status === 401 && (await refreshAccessToken())) {
    res = await send(true);
  }
  if (!res.ok) {
    const message = await res.text().catch(() => '');
    throw new Error(message || `Request failed (${res.status})`);
  }
  return (await res.json()) as T;
}

export interface AuthResult {
  data: AuthResponse;
}

export async function login(email: string, password: string): Promise<AuthResponse> {
  const body = JSON.stringify({ email, password, remember_me: true });
  const res = await fetch('/backend/auth/login', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body,
  });
  if (!res.ok) {
    const message = await res.text().catch(() => '');
    throw new Error(message || 'Login failed');
  }
  const parsed = (await res.json()) as AuthResult;
  tokenStore.access = parsed.data.access_token;
  tokenStore.refresh = parsed.data.refresh_token;
  tokenStore.user = parsed.data.user;
  return parsed.data;
}

export async function logout(): Promise<void> {
  try {
    await apiFetch('/auth/logout', { method: 'POST' });
  } catch {
    // Best effort; clear local state regardless.
  }
  tokenStore.clear();
}

export async function listNotifications(page = 1, perPage = 20): Promise<Paginated<Notification>> {
  return apiFetch<Paginated<Notification>>(`/notifications?page=${page}&per_page=${perPage}`);
}

export async function unreadCount(): Promise<number> {
  const token = tokenStore.access;
  const subject = token ? jwtSubject(token) : null;
  if (!subject) return 0;
  const res = await rawFetch(`/notifications/unread-count/${subject}`, {}, true);
  if (!res.ok) return 0;
  const body = (await res.json()) as { data: number };
  return typeof body.data === 'number' ? body.data : 0;
}

export async function markNotificationRead(id: string): Promise<void> {
  await apiFetch(`/notifications/${id}/read`, { method: 'PUT' });
}

export async function markAllNotificationsRead(): Promise<void> {
  await apiFetch('/notifications/read-all', { method: 'PUT' });
}

export async function listAnnouncements(page = 1, perPage = 20): Promise<Paginated<CourseAnnouncement>> {
  return apiFetch<Paginated<CourseAnnouncement>>(
    `/announcements?page=${page}&per_page=${perPage}&filters.is_published=true`,
  );
}

export async function listFiles(page = 1, perPage = 20): Promise<Paginated<StoredFile>> {
  return apiFetch<Paginated<StoredFile>>(`/files?page=${page}&per_page=${perPage}`);
}

export async function fileDownloadUrl(id: string): Promise<string> {
  const res = await apiFetch<{ data: string }>(`/files/${id}/download`);
  return res.data;
}

export async function listUpcomingDeadlines(studentId: string): Promise<Deadline[]> {
  const res = await apiFetch<{ data: Deadline[] }>(`/deadlines/upcoming/${studentId}`);
  return res.data;
}