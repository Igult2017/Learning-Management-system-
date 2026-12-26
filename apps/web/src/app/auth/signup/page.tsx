'use client';

import React, { useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useAuth } from '@/lib/auth-context';
import {
  signup as signupFn,
  validateEmail,
  validatePassword,
} from '@/lib/auth';
import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';
import * as z from 'zod';

const signupSchema = z.object({
  firstName: z.string().min(2, 'First name must be at least 2 characters'),
  lastName: z.string().min(2, 'Last name must be at least 2 characters'),
  email: z.string().min(1, 'Email is required').email('Invalid email address'),
  password: z.string()
    .min(8, 'Password must be at least 8 characters')
    .max(128, 'Password must be less than 128 characters')
    .regex(/[A-Z]/, 'Password must contain at least one uppercase letter')
    .regex(/[a-z]/, 'Password must contain at least one lowercase letter')
    .regex(/[0-9]/, 'Password must contain at least one number')
    .regex(/[!@#$%^&*(),.?":{}|<>]/, 'Password must contain at least one special character'),
  confirmPassword: z.string(),
  role: z.string().min(1, 'Please select a role'),
  agreeToTerms: z.boolean().refine((val) => val === true, {
    message: 'You must agree to the terms of service',
  }),
}).refine((data) => data.password === data.confirmPassword, {
  message: "Passwords don't match",
  path: ['confirmPassword'],
});

type SignupFormData = z.infer<typeof signupSchema>;

export default function SignupPage() {
  const router = useRouter();
  const { signup: signupAction, isLoading } = useAuth();
  const [error, setError] = useState<string | null>(null);

  const form = useForm<SignupFormData>({
    resolver: zodResolver(signupSchema),
    defaultValues: {
      firstName: '',
      lastName: '',
      email: '',
      password: '',
      confirmPassword: '',
      role: 'student',
      agreeToTerms: false,
    },
  });

  const onSubmit = async (data: SignupFormData) => {
    setError(null);
    try {
      await signupFn({
        email: data.email.trim().toLowerCase(),
        password: data.password,
        firstName: data.firstName.trim(),
        lastName: data.lastName.trim(),
        role: data.role as 'student' | 'instructor' | 'parent',
      });
      router.push('/dashboard');
    } catch (err: any) {
      setError(err.message || 'Signup failed. Please try again.');
    }
  };

  return (
    <div className="min-h-screen flex flex-col bg-gray-50">
      <div className="bg-white border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex-shrink-0 flex items-center">
              <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
              <span className="ml-2 text-sm font-medium text-gray-500">Admin</span>
            </div>
            <div className="hidden sm:flex items-center gap-4">
              <a href="/auth/login" className="text-sm font-medium text-gray-600 hover:text-gray-900">
                Already have an account? Sign in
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
                Create your account
              </h2>
              <p className="mt-2 text-sm text-gray-600">
                Join the Learning Management System today. Choose your role below.
              </p>
            </div>

            <div className="mt-8">
              <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-6">
                <div className="rounded-md bg-white shadow-sm p-4">
                  <div className="space-y-4">
                    {/* Name fields */}
                    <div className="grid grid-cols-2 gap-4">
                      <div className="col-span-2 md:col-span-1">
                        <div className="mb-4">
                          <label htmlFor="firstName" className="block text-sm font-medium text-gray-700">
                            First Name
                          </label>
                          <div className="mt-1">
                            <input
                              id="firstName"
                              name="firstName"
                              type="text"
                              autoComplete="given-name"
                              required
                              className={`
                                block w-full appearance-none rounded-md border text-sm
                                shadow-sm focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                                ${form.errors.firstName ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                              `}
                              placeholder="John"
                              {...form.errors.firstName && {
                                'aria-describedby': 'firstName-error',
                                'aria-invalid': 'true',
                              }}
                            />
                            {form.errors.firstName && (
                              <p id="firstName-error" className="mt-1 text-sm text-red-600">
                                {form.errors.firstName.message}
                              </p>
                            )}
                          </div>
                        </div>
                        <div className="mb-4">
                          <label htmlFor="lastName" className="block text-sm font-medium text-gray-700">
                            Last Name
                          </label>
                          <div className="mt-1">
                            <input
                              id="lastName"
                              name="lastName"
                              type="text"
                              autoComplete="family-name"
                              required
                              className={`
                                block w-full appearance-none rounded-md border text-sm
                                shadow-sm placeholder-gray-400 focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                                ${form.errors.lastName ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                              `}
                              placeholder="Doe"
                              {...form.errors.lastName && {
                                'aria-describedby': 'lastName-error',
                                'aria-invalid': 'true',
                              }}
                            />
                            {form.errors.lastName && (
                              <p id="lastName-error" className="mt-1 text-sm text-red-600">
                                {form.errors.lastName.message}
                              </p>
                            )}
                          </div>
                        </div>
                      </div>

                      <div className="mb-4">
                        <label htmlFor="email" className="block text-sm font-medium text-gray-700">
                          Email Address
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
                            {...form.errors.email && {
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

                      <div className="mb-4">
                        <label htmlFor="password" className="block text-sm font-medium text-gray-700">
                          Password
                        </label>
                        <div className="mt-1">
                          <input
                            id="password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            className={`
                              block w-full appearance-none rounded-md border text-sm
                              shadow-sm placeholder-gray-400 focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                              ${form.errors.password ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                            `}
                            placeholder="••••••••"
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

                      <div className="mb-4">
                        <label htmlFor="confirmPassword" className="block text-sm font-medium text-gray-700">
                          Confirm Password
                        </label>
                        <div className="mt-1">
                          <input
                            id="confirmPassword"
                            name="confirmPassword"
                            type="password"
                            autoComplete="new-password"
                            required
                            className={`
                              block w-full appearance-none rounded-md border text-sm
                              shadow-sm placeholder-gray-400 focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                              ${form.errors.confirmPassword ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                            `}
                            placeholder="••••••••"
                            {...form.errors.confirmPassword && {
                              'aria-describedby': 'confirmPassword-error',
                              'aria-invalid': 'true',
                            }}
                          />
                          {form.errors.confirmPassword && (
                            <p id="confirmPassword-error" className="mt-1 text-sm text-red-600">
                              {form.errors.confirmPassword.message}
                            </p>
                          )}
                        </div>
                      </div>

                      <div className="mb-4">
                        <label htmlFor="role" className="block text-sm font-medium text-gray-700">
                          I am a
                        </label>
                        <div className="mt-1">
                          <select
                            id="role"
                            name="role"
                            className={`
                              block w-full appearance-none rounded-md border text-sm
                              shadow-sm placeholder-gray-400 focus:outline-none focus:ring-2 focus:border-gray-300 focus:border-gray-500
                              ${form.errors.role ? 'border-red-500 focus:ring-red-500' : 'border-gray-300 focus:ring-gray-200 focus:ring-blue-500'}
                            `}
                            {...form.errors.role && {
                              'aria-describedby': 'role-error',
                              'aria-invalid': 'true',
                            }}
                          >
                            <option value="student">Student</option>
                            <option value="instructor">Instructor</option>
                            <option value="parent">Parent</option>
                          </select>
                          {form.errors.role && (
                            <p id="role-error" className="mt-1 text-sm text-red-600">
                              {form.errors.role.message}
                            </p>
                          )}
                        </div>
                      </div>

                      <div className="mb-4 flex items-start">
                        <div className="flex items-start">
                          <input
                            id="agreeToTerms"
                            name="agreeToTerms"
                            type="checkbox"
                            className="h-4 w-4 text-blue-600 border-gray-300 rounded focus:ring-blue-500 focus:ring-offset-0"
                          />
                          <div className="ml-2 text-sm">
                            <label htmlFor="agreeToTerms" className="text-gray-700">
                              I agree to the <a href="#" className="font-medium text-blue-600 hover:text-blue-500 underline">Terms of Service</a> and <a href="#" className="font-medium text-blue-600 hover:text-blue-500 underline">Privacy Policy</a>.
                            </label>
                          </div>
                        </div>
                        {form.errors.agreeToTerms && (
                          <p className="ml-4 mt-1 text-sm text-red-600">
                            {form.errors.agreeToTerms.message}
                          </p>
                        )}
                      </div>
                    </div>
                  </div>

                  <div className="mt-6">
                    <button
                      type="submit"
                      className="w-full flex justify-center py-2 px-4 border border-transparent rounded-md shadow-sm text-white font-medium text-sm hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 disabled:opacity-50 disabled:cursor-not-allowed"
                      disabled={isLoading}
                    >
                      {isLoading ? 'Creating Account...' : 'Create Account'}
                    </button>
                  </div>
                </div>
              </form>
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
      </div>
      <footer className="bg-white border-t border-gray-200">
        <div className="max-w-7xl mx-auto py-6 px-4 overflow-hidden sm:px-6 lg:px-8">
          <p className="text-sm text-gray-500 text-center">
            Already have an account?{' '}
            <Link href="/auth/login" className="font-medium text-blue-600 hover:text-blue-500">
              Sign in
            </Link>
          </p>
        </div>
      </footer>
    </div>
  );
}
