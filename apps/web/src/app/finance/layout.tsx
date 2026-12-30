"use client";

import { useEffect, useState } from "react";
import { useRouter, usePathname } from "next/navigation";
import { useAuth } from "@/lib/auth-context";
import Link from "next/link";

export default function FinanceLayout({ children }: { children: React.ReactNode }) {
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
      router.replace(`/finance/login?callbackUrl=${encodeURIComponent(pathname)}`);
      return;
    }

    // Check if user has FinanceOfficer or SystemAdmin role
    if (user.role !== "FinanceOfficer" && user.role !== "SystemAdmin" && user.role !== "CollegePrincipal") {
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
                <span className="ml-2 text-sm font-medium text-gray-500">Finance</span>
              </div>
            </div>
          </div>
        </div>
        <main className="flex-1 flex items-center justify-center min-h-[calc(100vh-112px)] bg-gray-50">
          <div className="flex flex-col items-center justify-center space-y-4">
            <div className="w-8 h-8 rounded-full bg-green-600 flex items-center justify-center animate-spin">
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

  if (!isAuthenticated || !user || (user.role !== "FinanceOfficer" && user.role !== "SystemAdmin" && user.role !== "CollegePrincipal")) {
    return null; // Will redirect via useEffect
  }

  const isReadOnly = user.role === "CollegePrincipal";

  return (
    <div className="min-h-screen bg-gray-50">
      <header className="bg-white border-b border-gray-200 sticky top-0 z-40">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between h-16">
            <div className="flex items-center">
              <div className="flex-shrink-0 flex items-center">
                <span className="text-xl font-bold text-gray-900 tracking-tight">LMS</span>
                <span className="ml-2 text-sm font-medium text-gray-500">Finance Portal</span>
              </div>
              <nav className="ml-10 flex items-baseline space-x-4" aria-label="Finance navigation">
                <Link
                  href="/finance/dashboard"
                  className="text-gray-900 hover:text-green-600 px-3 py-2 rounded-md text-sm font-medium"
                >
                  Dashboard
                </Link>
                <Link
                  href="/finance/fee-structures"
                  className="text-gray-900 hover:text-green-600 px-3 py-2 rounded-md text-sm font-medium"
                >
                  Fee Structures
                </Link>
                <Link
                  href="/finance/invoices"
                  className="text-gray-900 hover:text-green-600 px-3 py-2 rounded-md text-sm font-medium"
                >
                  Invoices
                </Link>
                <Link
                  href="/finance/payments"
                  className="text-gray-900 hover:text-green-600 px-3 py-2 rounded-md text-sm font-medium"
                >
                  Payments
                </Link>
                <Link
                  href="/finance/student-accounts"
                  className="text-gray-900 hover:text-green-600 px-3 py-2 rounded-md text-sm font-medium"
                >
                  Student Accounts
                </Link>
                <Link
                  href="/finance/reports"
                  className="text-gray-900 hover:text-green-600 px-3 py-2 rounded-md text-sm font-medium"
                >
                  Reports
                </Link>
              </nav>
            </div>
            <div className="flex items-center space-x-4">
              <span className="text-sm text-gray-700">
                {user.first_name} {user.last_name}
              </span>
              <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-green-100 text-green-800">
                {user.role === "CollegePrincipal" ? "Principal (View Only)" : user.role}
              </span>
            </div>
          </div>
        </div>
      </header>
      <main className="flex-1">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
          {isReadOnly && (
            <div className="mb-6 p-4 bg-blue-50 border border-blue-200 rounded-lg">
              <p className="text-sm text-blue-800">
                <strong>Read-Only Access:</strong> As College Principal, you can view financial reports but cannot modify fee structures, invoices, or payments.
              </p>
            </div>
          )}
          {children}
        </div>
      </main>
    </div>
  );
}