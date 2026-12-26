'use client';

import React, {
  createContext,
  useContext,
  useReducer,
  useEffect,
  useCallback,
  useMemo,
  ReactNode,
} from 'react';
import {
  AuthState,
  AuthState as AuthStateType,
  User,
  LoginCredentials,
  SignUpCredentials,
  authStorage,
  mockAuthService,
  AUTH_CONFIG,
} from './auth';

// Context type
interface AuthContextType extends AuthState {
  login: (credentials: LoginCredentials) => Promise<void>;
  signup: (credentials: SignUpCredentials) => Promise<void>;
  logout: () => Promise<void>;
  resetPassword: (email: string) => Promise<void>;
  resetPasswordConfirm: (token: string, newPassword: string) => Promise<void>;
  updateProfile: (updates: Partial<User>) => Promise<void>;
  refreshSession: () => Promise<void>;
  clearError: () => void;
}

const AuthContext = createContext<AuthContextType | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const [state, dispatch] = useReducer(authReducer, initialState);

  const authState: AuthStateType = useMemo(() => state, [state]);

  const login = async (credentials: LoginCredentials) => {
    dispatch({ type: 'AUTH_START' });
    try {
      const response = await mockAuthService.login(credentials);
      const user = response.user;
      authStorage.setToken(response.accessToken);
      authStorage.setRefreshToken(response.refreshToken);
      authStorage.setUser(user);
      dispatch({ type: 'AUTH_SUCCESS', payload: user });
    } catch (error: any) {
      dispatch({ type: 'AUTH_FAILURE', payload: error.message || 'Login failed' });
      throw error;
    }
  };

  const signup = async (data: SignUpCredentials) => {
    dispatch({ type: 'AUTH_START' });
    try {
      const response = await mockAuthService.signup(data);
      const user = response.user;
      authStorage.setToken(response.accessToken);
      authStorage.setRefreshToken(response.refreshToken);
      authStorage.setUser(user);
      dispatch({ type: 'AUTH_SUCCESS', payload: user });
    } catch (error: any) {
      dispatch({ type: 'AUTH_FAILURE', payload: error.message || 'Signup failed' });
      throw error;
    }
  };

  const logout = async () => {
    try {
      await mockAuthService.logout();
    } catch {
      // Ignore logout errors
    }
    authStorage.clearAll();
    dispatch({ type: 'AUTH_LOGOUT' });
  };

  const resetPassword = async (email: string) => {
    dispatch({ type: 'AUTH_START' });
    try {
      await new Promise(resolve => setTimeout(resolve, 1000));
      // In real app: await supabase.auth.resetPasswordForEmail(email)
      dispatch({ type: 'AUTH_SUCCESS', payload: null as any });
    } catch (error: any) {
      dispatch({ type: 'AUTH_FAILURE', payload: error.message || 'Failed to send reset email' });
      throw error;
    }
  };

  const resetPasswordConfirm = async (token: string, newPassword: string) => {
    dispatch({ type: 'AUTH_START' });
    try {
      await new Promise(resolve => setTimeout(resolve, 1000));
      // In real app: await supabase.auth.resetPasswordForEmail(token, newPassword)
      dispatch({ type: 'AUTH_SUCCESS', payload: null as any });
    } catch (error: any) {
      dispatch({ type: 'AUTH_FAILURE', payload: error.message || 'Failed to reset password' });
      throw error;
    }
  };

  const updateProfile = async (updates: Partial<User>) => {
    dispatch({ type: 'AUTH_START' });
    try {
      await new Promise(resolve => setTimeout(resolve, 1000));
      const currentUser = state.user;
      if (!currentUser) throw new Error('No user logged in');
      const updatedUser = { ...currentUser, ...updates };
      authStorage.setUser(updatedUser);
      dispatch({ type: 'AUTH_SUCCESS', payload: updatedUser });
    } catch (error: any) {
      dispatch({ type: 'AUTH_FAILURE', payload: error.message || 'Failed to update profile' });
      throw error;
    }
  };

  const refreshSession = async () => {
    const token = authStorage.getRefreshToken();
    if (!token) {
      dispatch({ type: 'AUTH_LOGOUT' });
      return;
    }
    try {
      const response = await mockAuthService.refreshToken(token);
      authStorage.setToken(response.accessToken);
      authStorage.setRefreshToken(response.refreshToken);
      authStorage.setUser(response.user);
      dispatch({ type: 'AUTH_SUCCESS', payload: response.user });
    } catch {
      authStorage.clearAll();
      dispatch({ type: 'AUTH_LOGOUT' });
    }
  };

  const clearError = () => {
    dispatch({ type: 'AUTH_SUCCESS', payload: state.user }); // Clear error by re-dispatching current user
  };

  // Initialize auth state from localStorage on mount
  useEffect(() => {
    const storedUser = authStorage.getUser();
    const token = authStorage.getToken();
    if (storedUser && token) {
      dispatch({ type: 'AUTH_SUCCESS', payload: storedUser });
    } else {
      dispatch({ type: 'AUTH_LOGOUT' });
    }
  }, []);

  return (
    <AuthContext.Provider value={{ ...state, login, logout, signup, resetPassword, resetPasswordConfirm, updateProfile, refreshSession, clearError }}>
      {children}
    </AuthContext.Provider>
  );
}

interface AuthState {
  user: User | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
}

const initialState: AuthState = {
  user: null,
  isAuthenticated: false,
  isLoading: true,
  error: null,
};

function authReducer(state: AuthState, action: any): AuthState {
  switch (action.type) {
    case 'AUTH_START':
      return { ...state, isLoading: true, error: null };
    case 'AUTH_SUCCESS':
      return {
        ...state,
        user: action.payload,
        isAuthenticated: !!action.payload,
        isLoading: false,
        error: null,
      };
    case 'AUTH_FAILURE':
      return { ...state, isLoading: false, error: action.payload };
    case 'AUTH_LOGOUT':
      return { ...state, user: null, isAuthenticated: false, isLoading: false, error: null };
    default:
      return state;
  }
}

export function useAuth() {
  const context = useContext(AuthContext);
  if (!context) {
    throw new Error('useAuth must be used within an AuthProvider');
  }
  return context;
}

export default AuthContext;