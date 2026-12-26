'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { login } from '@/lib/api';

export default function LoginPage() {
  const router = useRouter();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  async function handleSubmit(event: React.FormEvent) {
    event.preventDefault();
    setError('');
    setLoading(true);
    try {
      await login(email.trim(), password);
      const user = (await import('@/lib/api')).decodeJwtPayload(
        (await import('@/lib/api')).tokenStore.access || ''
      );
      const role = (user as any)?.role;
      switch (role) {
        case 'Student':
          router.replace('/student/dashboard');
          break;
        case 'Parent':
          router.replace('/parent/dashboard');
          break;
        case 'Lecturer':
        case 'Instructor':
          router.replace('/instructor/dashboard');
          break;
        case 'Admin':
        case 'SuperAdmin':
        case 'SystemAdmin':
        case 'CollegePrincipal':
        case 'Registrar':
        case 'HeadOfDepartment':
        case 'FinanceOfficer':
          router.replace('/admin/dashboard');
          break;
        default:
          router.replace('/dashboard');
      }
      router.refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Login failed. Check your email and password.');
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="login-page">
      <div className="login-card">
        <div className="login-brand">
          <span className="login-brand-mark">I</span>
          <div>
            <strong>INTLS</strong>
            <small>Institution</small>
          </div>
        </div>

        <h1>Student login</h1>
        <p className="login-sub">Sign in to view your courses, deadlines, notifications and library.</p>

        <form onSubmit={handleSubmit} className="login-form">
          <label htmlFor="email">Email</label>
          <input
            id="email"
            type="email"
            autoComplete="email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
          />

          <label htmlFor="password">Password</label>
          <input
            id="password"
            type="password"
            autoComplete="current-password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            required
          />

          {error && <div className="login-error" role="alert">{error}</div>}

          <button type="submit" className="btn-primary" disabled={loading}>
            {loading ? 'Signing in…' : 'Sign in'}
          </button>
        </form>

        <p className="login-hint">
          Demo: <code>student@intls.edu</code> / <code>password123</code> (when the API is running).
        </p>
        <p className="login-foot">
          <Link href="/">← Back to site</Link>
        </p>
      </div>
    </div>
  );
}