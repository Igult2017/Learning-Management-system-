'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useAuth } from '@/lib/auth-context';
import {
  login as loginFn,
  validateEmail,
  validatePassword,
} from '@/lib/auth';
import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';
import * as z from 'zod';

const loginSchema = z.object({
  email: z.string().min(1, 'Email is required').email('Invalid email address'),
  password: z.string().min(1, 'Password is required').min(8, 'Password must be at least 8 characters'),
  rememberMe: z.boolean().optional(),
});

type LoginFormData = z.infer<typeof loginSchema>;

export default function LoginPage() {
  const router = useRouter();
  const { login: loginAction, isLoading } = useAuth();
  const [error, setError] = useState<string | null>(null);

  const form = useForm<LoginFormData>({
    resolver: zodResolver(loginSchema),
    defaultValues: {
      email: '',
      password: '',
      rememberMe: false,
    },
  });

  const onSubmit = async (data: LoginFormData) => {
    setError(null);
    try {
      await loginAction({
        email: data.email.trim().toLowerCase(),
        password: data.password,
        rememberMe: data.rememberMe ?? false,
      });
      
      // Redirect based on user role
      const userRole = data.email.includes("admin") ? "SystemAdmin" : 
                       data.email.includes("finance") ? "FinanceOfficer" :
                       data.email.includes("worker") ? "Worker" :
                       data.email.includes("instructor") || data.email.includes("lecturer") ? "Lecturer" : "Student";
      
      const redirectMap: Record<string, string> = {
        SystemAdmin: "/admin",
        FinanceOfficer: "/finance/dashboard",
        Worker: "/worker/dashboard",
        Lecturer: "/instructor",
        Student: "/student/dashboard",
      };
      
      router.push(redirectMap[userRole] || "/dashboard");
    } catch (err: any) {
      setError(err.message || 'Login failed. Please try again.');
    }
  };

  return (
    <div className="min-h-screen flex flex-col bg-gray-50">
      {/* Header */}
      <div className="bg-white border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex items-center">
              <div className="flex-shrink-0 flex items-center">
                <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
                <span className="ml-2 text-sm font-medium text-gray-500">Admin</span>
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
            <div className="md:grid md:grid-cols-2 md:gap-6">
              <div className="mt-8 md:mt-0 md:col-span-1">
                <h2 className="mt-6 text-2xl font-bold text-gray-900">
                  Sign in to your account
                </h2>
                <p className="mt-2 text-sm text-gray-600">
                  Enter your credentials below to access the Learning Management System.
                </p>
              </div>

              <div className="mt-8 md:mt-0 md:col-span-1">
                <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
                  <div className="rounded-md bg-white shadow-sm p-4">
                    <div className="space-y-4">
                      <div>
                        <label htmlFor="email" className="block text-sm font-medium text-gray-700">
                          Email address
                        </label>
                        <div className="mt-1">
                          <input
                            id="email"
                            name="email"
                            type="email"
                            autoComplete="email"
                            required
                            className={`
                              block w-full appearance-none rounded-md border text-sm
                              shadow-sm placeholder-gray-400 focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                              ${form.errors.email ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                            `}
                            placeholder="name@company.com"
                            {...form.getFieldState('email').error && {
                              'aria-describedby': 'email-error',
                              'aria-invalid': 'true',
                            }}
                          />
                          {form.errors.email && (
                            <p id="email-error" className="mt-1 text-sm text-red-600">
                              {form.errors.email.message}
                            </p>
                          )}
                        </div>
                      </div>

                      <div className="mt-6">
                        <label htmlFor="password" className="block text-sm font-medium text-gray-700">
                          Password
                        </label>
                        <div className="mt-1">
                          <input
                            id="password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            className={`
                              block w-full appearance-none rounded-md border text-sm
                              shadow-sm placeholder-gray-400 focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                              ${form.errors.password ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                            `}
                            {...form.errors.password && {
                              'aria-describedby': 'password-error',
                              'aria-invalid': 'true',
                            }}
                          />
                          {form.errors.password && (
                            <p id="password-error" className="mt-1 text-sm text-red-600">
                              {form.errors.password.message}
                            </p>
                          )}
                        </div>
                      </div>

                      <div className="flex items-center justify-between">
                        <div className="flex items-center">
                          <input
                            id="remember-me"
                            name="rememberMe"
                            type="checkbox"
                            className="h-4 w-4 text-blue-600 border-gray-300 rounded focus:ring-blue-500 focus:ring-offset-0"
                          />
                          <label htmlFor="remember-me" className="ml-2 block text-sm text-gray-700">
                            Remember me
                          </label>
                        </div>

                        <div className="text-sm">
                          <a href="#" className="font-medium text-blue-600 hover:text-blue-500">
                            Forgot password?
                          </a>
                        </div>
                      </div>

                      <div className="mt-6">
                        <button
                          type="submit"
                          className={`
                            w-full flex justify-center py-2 px-4 border border-transparent rounded-md shadow-sm text-white font-medium text-sm hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500
                            disabled:opacity-50 disabled:cursor-not-allowed
                          `}
                          disabled={isLoading}
                        >
                          {isLoading ? 'Signing in...' : 'Sign in'}
                        </button>
                      </div>
                    </div>
                  </div>

                  <div className="mt-6">
                    <div className="relative">
                      <div className="absolute inset-0 flex items-center">
                        <div className="w-full border-t border-gray-200"></div>
                      </div>
                      <div className="relative flex justify-center text-xs uppercase text-gray-500 mt-2 bg-white px-2">
                        Or sign up with
                      </div>
                    </div>
                  </div>

                  <div className="mt-6 grid grid-cols-2 gap-3">
                    <button type="button" className="flex items-center justify-center px-4 py-2 border border-gray-300 rounded-md shadow-sm text-sm font-medium text-gray-700 bg-white hover:bg-gray-100 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-gray-500">
                      Google
                    </button>
                    <button type="button" className="flex items-center justify-center px-4 py-2 border border-gray-300 rounded-md shadow-sm text-sm font-medium text-gray-700 bg-white hover:bg-gray-100 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-gray-500">
                      Microsoft
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </main>

      <footer className="bg-white border-t border-gray-200">
        <div className="max-w-7xl mx-auto py-6 px-4 overflow-hidden sm:px-6 lg:px-8">
          <p className="text-sm text-gray-500 text-center">
            Don't have an account?{' '}
            <Link href="/auth/sign-up" className="font-medium text-blue-600 hover:text-blue-500">
              Sign up for free
            </Link>
          </p>
        </div>
      </footer>
    </div>
  );
}
