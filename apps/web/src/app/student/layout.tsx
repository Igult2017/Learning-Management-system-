"use client";

import { useEffect, useState } from "react";
import { useRouter, usePathname } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import Link from "next/link";

export default function StudentLayout({ children }: { children: React.ReactNode }) {
  const { user, isAuthenticated, isLoading } = useAuth();
  const router = useRouter();
  const pathname = usePathname();
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    setMounted(true);
  }, []);

  useEffect(() => {
    if (!mounted) return;
    if (isLoading) return;

    if (!isAuthenticated || !user) {
      router.replace(`/auth/login?callbackUrl=${encodeURIComponent(pathname)}`);
      return;
    }

    // Check if user has Student role
    if (user.role !== "Student") {
      router.replace("/auth/login");
      return;
    }
  }, [isAuthenticated, isLoading, user, router, pathname, mounted]);

  if (!mounted || isLoading) {
    return (
      <div className="min-h-screen flex flex-col bg-gray-50">
        <div className="bg-white border-b border-gray-200">
          <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div className="flex justify-between h-16">
              <div className="flex-shrink-0 flex items-center">
                <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
                <span className="ml-2 text-sm font-medium text-gray-500">Student Portal</span>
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
        </main>
      </div>
    );
  }

  if (!isAuthenticated || !user || user.role !== "Student") {
    return null;
  }

  return (
    <div className="min-h-screen bg-gray-50">
      <header className="bg-white border-b border-gray-200 sticky top-0 z-40">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex items-center">
              <div className="flex-shrink-0 flex items-center">
                <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
                <span className="ml-2 text-sm font-medium text-gray-500">Student Portal</span>
              </div>
              <nav className="ml-10 flex items-baseline space-x-4" aria-label="Student navigation">
                <Link href="/student/dashboard" className="text-gray-900 hover:text-blue-600 px-3 py-2 rounded-md text-sm font-medium">Dashboard</Link>
                <Link href="/student/courses" className="text-gray-900 hover:text-blue-600 px-3 py-2 rounded-md text-sm font-medium">My Courses</Link>
                <Link href="/student/assignments" className="text-gray-900 hover:text-blue-600 px-3 py-2 rounded-md text-sm font-medium">Assignments</Link>
                <Link href="/student/grades" className="text-gray-900 hover:text-blue-600 px-3 py-2 rounded-md text-sm font-medium">Grades</Link>
                <Link href="/student/discussion" className="text-gray-900 hover:text-blue-600 px-3 py-2 rounded-md text-sm font-medium">Discussions</Link>
              </nav>
            </div>
            <div className="flex items-center space-x-4">
              <div className="flex items-center space-x-3">
                <div className="w-8 h-8 rounded-full bg-blue-600 flex items-center justify-center text-white font-medium">
                  {user.first_name?.charAt(0) || "S"}{user.last_name?.charAt(0) || "T"}
                </div>
                <div className="hidden sm:block">
                  <p className="text-sm font-medium text-gray-900">{user.first_name} {user.last_name}</p>
                  <p className="text-xs text-gray-500">Student</p>
                </div>
              </div>
              <a href="/auth/logout" className="text-sm text-gray-600 hover:text-gray-900">Sign out</a>
            </div>
          </div>
        </div>
      </header>
      <main className="flex-1">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
          {children}
        </div>
      </main>
    </div>
  );
}