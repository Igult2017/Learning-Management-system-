// Core API client for the college LMS.
// All requests go through the /backend/* Next.js rewrite, which forwards to the
// Rust API under /api/v1/*. The API authenticates with a Bearer JWT, so the
// access token is kept in localStorage and attached automatically. On a 401 we
// try a single refresh with the refresh token before failing.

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
