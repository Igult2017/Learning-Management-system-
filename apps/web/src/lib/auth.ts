// ============================================================================
// Authentication Types & Interfaces
// Ready for Supabase integration - swap implementations when ready
// ============================================================================

export interface User {
  id: string;
  email: string;
  firstName: string;
  lastName: string;
  role: 'student' | 'instructor' | 'parent' | 'admin' | 'super_admin';
  avatarUrl?: string;
  phone?: string;
  emailVerified: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface AuthState {
  user: User | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
}

export interface LoginCredentials {
  email: string;
  password: string;
  rememberMe?: boolean;
}

export interface SignUpCredentials {
  email: string;
  password: string;
  confirmPassword: string;
  firstName: string;
  lastName: string;
  role: 'student' | 'instructor' | 'parent';
  phone?: string;
  agreeToTerms: boolean;
}

export interface AuthResponse {
  user: User;
  accessToken: string;
  refreshToken: string;
  expiresIn: number;
}

export interface AuthError {
  code: string;
  message: string;
  details?: string;
}

// Auth action types for reducer
export type AuthAction =
  | { type: 'AUTH_START' }
  | { type: 'AUTH_SUCCESS'; payload: User }
  | { type: 'AUTH_FAILURE'; payload: string }
  | { type: 'AUTH_LOGOUT' }
  | { type: 'AUTH_INIT'; payload: User | null };

// ============================================================================
// Auth Configuration
// ============================================================================

export const AUTH_CONFIG = {
  // When ready for Supabase, replace with Supabase client
  provider: 'supabase',
  supabaseUrl: process.env.NEXT_PUBLIC_SUPABASE_URL || '',
  supabaseAnonKey: process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY || '',
  
  // Password requirements
  password: {
    minLength: 8,
    requireUppercase: true,
    requireLowercase: true,
    requireNumber: true,
    requireSpecialChar: true,
  },
  
  // Session config
  session: {
    maxAge: 7 * 24 * 60 * 60 * 1000, // 7 days
    refreshThreshold: 5 * 60 * 1000, // Refresh 5 minutes before expiry
  },
};

// ============================================================================
// Password Validation Helpers
// ============================================================================

export interface PasswordValidationResult {
  isValid: boolean;
  errors: string[];
}

export function validatePassword(password: string): PasswordValidationResult {
  const errors: string[] = [];
  
  if (password.length < AUTH_CONFIG.password.minLength) {
    errors.push(`Password must be at least ${AUTH_CONFIG.password.minLength} characters`);
  }
  if (AUTH_CONFIG.password.requireUppercase && !/[A-Z]/.test(password)) {
    errors.push('Password must contain at least one uppercase letter');
  }
  if (AUTH_CONFIG.password.requireLowercase && !/[a-z]/.test(password)) {
    errors.push('Password must contain at least one lowercase letter');
  }
  if (AUTH_CONFIG.password.requireNumber && !/\d/.test(password)) {
    errors.push('Password must contain at least one number');
  }
  if (AUTH_CONFIG.password.requireSpecialChar && !/[!@#$%^&*(),.?":{}|<>]/.test(password)) {
    errors.push('Password must contain at least one special character');
  }

  return {
    isValid: errors.length === 0,
    errors,
  };
}

export function validateEmail(email: string): boolean {
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  return emailRegex.test(email);
}

export function validatePhone(phone: string): boolean {
  const phoneRegex = /^\+?[\d\s-]{10,}$/;
  return phoneRegex.test(phone);
}

// ============================================================================
// Local Storage Helpers (temporary - replace with Supabase auth)
// ============================================================================

const STORAGE_KEYS = {
  AUTH_TOKEN: 'lms_auth_token',
  REFRESH_TOKEN: 'lms_refresh_token',
  USER: 'lms_user',
  AUTH_TIMESTAMP: 'lms_auth_timestamp',
};

export const authStorage = {
  getToken(): string | null {
    if (typeof window === 'undefined') return null;
    return localStorage.getItem(STORAGE_KEYS.AUTH_TOKEN);
  },
  
  setToken(token: string): void {
    if (typeof window === 'undefined') return;
    localStorage.setItem(STORAGE_KEYS.AUTH_TOKEN, token);
  },
  
  removeToken(): void {
    if (typeof window === 'undefined') return;
    localStorage.removeItem(STORAGE_KEYS.AUTH_TOKEN);
  },
  
  getRefreshToken(): string | null {
    if (typeof window === 'undefined') return null;
    return localStorage.getItem(STORAGE_KEYS.REFRESH_TOKEN);
  },
  
  setRefreshToken(token: string): void {
    if (typeof window === 'undefined') return;
    localStorage.setItem(STORAGE_KEYS.REFRESH_TOKEN, token);
  },
  
  removeRefreshToken(): void {
    if (typeof window === 'undefined') return;
    localStorage.removeItem(STORAGE_KEYS.REFRESH_TOKEN);
  },
  
  getUser(): User | null {
    if (typeof window === 'undefined') return null;
    try {
      const stored = localStorage.getItem(STORAGE_KEYS.USER);
      return stored ? JSON.parse(stored) : null;
    } catch {
      return null;
    }
  },
  
  setUser(user: User): void {
    if (typeof window === 'undefined') return;
    localStorage.setItem(STORAGE_KEYS.USER, JSON.stringify(user));
  },
  
  removeUser(): void {
    if (typeof window === 'undefined') return;
    localStorage.removeItem(STORAGE_KEYS.USER);
  },
  
  clearAll(): void {
    if (typeof window === 'undefined') return;
    localStorage.removeItem(STORAGE_KEYS.AUTH_TOKEN);
    localStorage.removeItem(STORAGE_KEYS.REFRESH_TOKEN);
    localStorage.removeItem(STORAGE_KEYS.USER);
    localStorage.removeItem(STORAGE_KEYS.AUTH_TIMESTAMP);
  },
  
  isAuthenticated(): boolean {
    const token = this.getToken();
    const user = this.getUser();
    return !!token && !!user;
  },
};

// ============================================================================
// Mock Auth Service (replace with Supabase when ready)
// ============================================================================

// This is a mock implementation for development.
// When you're ready to connect Supabase, replace these functions
// with actual Supabase client calls.

export const mockAuthService = {
  async login(credentials: LoginCredentials): Promise<AuthResponse> {
    // Simulate network delay
    await new Promise(resolve => setTimeout(resolve, 1000));
    
    // Mock validation - in production, this calls Supabase
    if (credentials.email === 'demo@instructor.edu' && credentials.password === 'password123') {
      return {
        user: {
          id: 'usr_001',
          email: 'demo@instructor.edu',
          firstName: 'Sarah',
          lastName: 'Martinez',
          role: 'instructor',
          emailVerified: true,
          createdAt: '2024-01-15T00:00:00Z',
          updatedAt: '2024-12-26T00:00:00Z',
        },
        accessToken: 'mock_access_token_' + Date.now(),
        refreshToken: 'mock_refresh_token_' + Date.now(),
        expiresIn: 7 * 24 * 60 * 60,
      };
    }
    
    if (credentials.email === 'admin@lms.edu' && credentials.password === 'admin123') {
      return {
        user: {
          id: 'usr_002',
          email: 'admin@lms.edu',
          firstName: 'Admin',
          lastName: 'User',
          role: 'admin',
          emailVerified: true,
          createdAt: '2024-01-15T00:00:00Z',
          updatedAt: '2024-12-26T00:00:00Z',
        },
        accessToken: 'mock_access_token_' + Date.now(),
        refreshToken: 'mock_refresh_token_' + Date.now(),
        expiresIn: 7 * 24 * 60 * 60,
      };
    }
    
    if (credentials.email === 'student@lms.edu' && credentials.password === 'student123') {
      return {
        user: {
          id: 'usr_003',
          email: 'student@lms.edu',
          firstName: 'Alice',
          lastName: 'Johnson',
          role: 'student',
          emailVerified: true,
          createdAt: '2024-01-15T00:00:00Z',
          updatedAt: '2024-12-26T00:00:00Z',
        },
        accessToken: 'mock_access_token_' + Date.now(),
        refreshToken: 'mock_refresh_token_' + Date.now(),
        expiresIn: 7 * 24 * 60 * 60,
      };
    }
    
    throw new Error('Invalid email or password');
  },
  
  async signup(data: SignUpCredentials): Promise<AuthResponse> {
    await new Promise(resolve => setTimeout(resolve, 1500));
    
    // Mock validation
    if (data.password !== data.confirmPassword) {
      throw new Error('Passwords do not match');
    }
    
    return {
      user: {
        id: 'usr_' + Date.now(),
        email: data.email,
        firstName: data.firstName,
        lastName: data.lastName,
        role: data.role,
        emailVerified: false,
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
      },
      accessToken: 'mock_access_token_' + Date.now(),
      refreshToken: 'mock_refresh_token_' + Date.now(),
      expiresIn: 7 * 24 * 60 * 60,
    };
  },
  
  async logout(): Promise<void> {
    await new Promise(resolve => setTimeout(resolve, 500));
    // No-op for mock
  },
  
  async refreshToken(token: string): Promise<AuthResponse> {
    await new Promise(resolve => setTimeout(resolve, 500));
    return {
      user: authStorage.getUser()!,
      accessToken: 'mock_access_token_' + Date.now(),
      refreshToken: token,
      expiresIn: 7 * 24 * 60 * 60,
    };
  },
};

/**
 * When ready to switch to Supabase, replace mockAuthService with:
 * 
 * import { createClient } from '@supabase/supabase-js';
 * const supabase = createClient(process.env.NEXT_PUBLIC_SUPABASE_URL!, process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY!);
 * 
 * export const authService = {
 *   async login(credentials) {
 *     const { data, error } = await supabase.auth.signInWithPassword({
 *       email: credentials.email,
 *       password: credentials.password,
 *     });
 *     if (error) throw new Error(error.message);
 *     return { user: data.user, ...data.session };
 *   },
 *   ...
 * }
 */
