// Authentication types and functions for the college LMS API.
import { apiFetch } from "./client";
import { tokenStore } from "./client";
import type { AuthResponse } from "./client";

export type UserRole =
  | "SystemAdmin"
  | "Lecturer"
  | "Student"
  | "FinanceOfficer"
  | "Worker"
  | "CollegePrincipal";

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
