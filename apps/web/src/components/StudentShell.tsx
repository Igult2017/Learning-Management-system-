'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useEffect, useState } from 'react';
import { jwtSubject, tokenStore, logout } from '@/lib/api';

export default function StudentShell({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const [ready, setReady] = useState(false);
  const [user, setUser] = useState<{ first_name: string; last_name: string; email: string } | null>(null);

  useEffect(() => {
    const subject = jwtSubject(tokenStore.access ?? '');
    const stored = tokenStore.user;
    if (!tokenStore.access || !subject) {
      router.replace('/login');
      return;
    }
    // The token subject is the user id; the stored profile carries the name.
    setUser(stored ?? { first_name: 'Student', last_name: '', email: '' });
    setReady(true);
  }, [router]);

  async function handleLogout() {
    await logout();
    router.replace('/login');
  }

  if (!ready) {
    return (
      <div className="shell-center">
        <div className="shell-spinner" />
      </div>
    );
  }

  const initials = user
    ? `${user.first_name?.charAt(0) ?? ''}${user.last_name?.charAt(0) ?? ''}`.toUpperCase() || 'S'
    : 'S';

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="sidebar-brand">
          <span className="sidebar-brand-mark">I</span>
          <span className="sidebar-brand-text">
            INTLS
            <small>Institution</small>
          </span>
        </div>

        <nav className="sidebar-nav" aria-label="Student">
          <Link href="/dashboard" className="sidebar-link">
            <span aria-hidden>▦</span> Dashboard
          </Link>
          <Link href="/dashboard/notifications" className="sidebar-link">
            <span aria-hidden>●</span> Notifications
          </Link>
          <Link href="/dashboard/announcements" className="sidebar-link">
            <span aria-hidden>📢</span> Announcements
          </Link>
          <Link href="/dashboard/library" className="sidebar-link">
            <span aria-hidden>▤</span> Library
          </Link>
        </nav>

        <div className="sidebar-footer">
          <div className="sidebar-user">
            <div className="avatar">{initials}</div>
            <div className="sidebar-user-meta">
              <strong>
                {user?.first_name} {user?.last_name}
              </strong>
              <span>{user?.email}</span>
            </div>
          </div>
          <button type="button" className="sidebar-logout" onClick={handleLogout}>
            Sign out
          </button>
        </div>
      </aside>

      <div className="shell-main">
        <main className="shell-content">{children}</main>
      </div>
    </div>
  );
}