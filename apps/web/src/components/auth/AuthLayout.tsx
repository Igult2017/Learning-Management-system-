'use client';

import React, { useEffect, useState } from 'react';
import Link from 'next/link';
import { useRouter, usePathname } from 'next/navigation';
import { useAuth } from '@/lib/auth-context';

interface AuthLayoutProps {
  children: React.ReactNode;
}

export function AuthLayout({ children }: AuthLayoutProps) {
  const { user, isAuthenticated, isLoading } = useAuth();
  const router = useRouter();
  const pathname = usePathname();
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    setMounted(true);
  }, []);

  // Redirect authenticated users away from auth pages
  useEffect(() => {
    if (!mounted) return;
    if (isLoading) return;
    
    if (isAuthenticated && (pathname === '/auth/login' || pathname === '/auth/signup')) {
      router.replace('/dashboard');
    }
  }, [isAuthenticated, isLoading, router, pathname]);

  if (!mounted || isLoading) {
    return (
      <div className="min-h-screen flex flex-col bg-gray-50">
        <div className="flex items-center justify-center min-h-screen bg-gray-50">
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
      </div>
    );
  }

  return (
    <div className="min-h-screen flex flex-col bg-gray-50">
      {/* Header */}
      <div className="bg-white border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex-shrink-0 flex items-center">
              <div className="flex-shrink-0 flex items-center">
                <div className="flex-shrink-0 flex items-center">
                  <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
                  <span className="ml-2 text-sm font-medium text-gray-500">Learning Management System</span>
                </div>
              </div>
            </div>
            <div className="hidden sm:flex items-center gap-4">
              <a href="/" className="text-sm font-medium text-gray-600 hover:text-gray-900">
                Back to Home
              </a>
            </div>
          </div>
        </div>
      </div>

      <main className="flex-1">
        <div className="py-10 sm:px-6 lg:px-8">
          <div className="max-w-md mx-auto">
            <div className="mt-8">
              <h2 className="mt-6 text-2xl font-bold text-gray-900">
                {pathname.includes('signup') ? 'Create your account' : 'Sign in to your account'}
              </h2>
              <p className="mt-2 text-sm text-gray-600">
                {pathname.includes('signup') ? 'Create your new LMS account.' : 'Enter your credentials below to access the Learning Management System.'}
              </p>
            </div>

            <div className="mt-8">
              {children}
            </div>
          </div>
        </div>
      </main>

      <footer className="bg-white border-t border-gray-200">
        <div className="max-w-7xl mx-auto py-6 px-4 overflow-hidden sm:px-6 lg:px-8">
          <div className="text-center">
            <p className="text-sm text-gray-500">
              © {new Date().getFullYear()} INTLS LMS. All rights reserved.
            </p>
          </div>
        </div>
      </footer>
    </div>
  );
}

export default AuthLayout;