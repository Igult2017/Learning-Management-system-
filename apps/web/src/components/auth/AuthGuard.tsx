'use client';

import React, { useEffect, useState } from 'react';
import { useRouter, usePathname } from 'next/navigation';
import { useAuth } from '@/lib/auth-context';

interface AuthGuardProps {
  children: React.ReactNode;
  redirectTo?: string;
  requireAuth?: boolean;
}

export function AuthGuard({
  children,
  redirectTo = '/auth/login',
  requireAuth = true,
}: AuthGuardProps) {
  const { user, isAuthenticated, isLoading, error } = useAuth();
  const router = useRouter();
  const pathname = usePathname();
  const [mounted, setMounted] = useState(false);

  // Wait for auth state to initialize
  useEffect(() => {
    setMounted(true);
  }, []);

  // Redirect logic
  useEffect(() => {
    if (!mounted) return;

    if (isLoading) return; // Wait for auth state to load

    if (requireAuth) {
      if (!isAuthenticated || !user) {
        router.replace(`${redirectTo}?callbackUrl=${encodeURIComponent(pathname)}`);
      }
    } else {
      // If user is authenticated and on auth pages, redirect to dashboard
      if (isAuthenticated && (pathname === '/auth/login' || pathname === '/auth/signup')) {
        router.replace('/dashboard');
      }
    }
  }, [isAuthenticated, isLoading, isLoading === false, user, router, pathname, requireAuth, redirectTo]);

  // While loading, show a skeleton/loading state
  if (!mounted || isLoading) {
    return (
      <div className="min-h-screen flex flex-col bg-gray-50">
        <div className="bg-white border-b border-gray-200">
          <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div className="flex justify-between h-16">
              <div className="flex-shrink-0 flex items-center">
                <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
                <span className="ml-2 text-sm font-medium text-gray-500">Admin</span>
              </div>
            </div>
          </div>
        </div>
        <main className="flex-1 flex items-center justify-center min-h-[calc(100vh-112px)] bg-gray-50">
          <div className="flex flex-col items-center justify-center space-y-4">
            <div className="w-8 h-8 rounded-full bg-blue-600 flex items-center justify-center animate-spin">
              <svg className="w-6 h-6 text-white" viewBox="0 0 24 24">
                <circle cx="12" cy="12" r="3" stroke="currentColor" strokeWidth="2"/>
                <circle cx="12" cy="12" r="7" stroke="currentColor" strokeWidth="2" strokeDasharray="44" strokeDasharray="44"/>
              </svg>
            </div>
            <p className="text-sm text-gray-600">Loading...</p>
          </div>
        </div>
      </main>
    </div>
  );
}

export function useAuthGuard() {
  const { user, isAuthenticated, isLoading } = useAuth();
  return {
    user,
    isAuthenticated,
    isLoading,
    isAuthenticatedAndLoaded: isAuthenticated && !isLoading,
    isUnauthenticatedAndLoaded: !isAuthenticated && !isLoading,
  };
}

export default AuthGuard;