'use client';

import Link from 'next/link';
import { useEffect, useState } from 'react';
import { listAnnouncements, type CourseAnnouncement } from '@/lib/api';
import { demoAnnouncements } from '@/lib/demo';

type Mode = 'loading' | 'live' | 'demo';

function formatDate(iso: string | null) {
  if (!iso) return 'Scheduled';
  try {
    return new Date(iso).toLocaleDateString(undefined, {
      month: 'short',
      day: 'numeric',
      year: 'numeric',
    });
  } catch {
    return iso;
  }
}

export default function AnnouncementsPage() {
  const [mode, setMode] = useState<Mode>('loading');
  const [items, setItems] = useState<CourseAnnouncement[]>([]);
  const [error, setError] = useState('');

  async function load() {
    try {
      const res = await listAnnouncements(1, 50);
      setItems(res.items);
      setMode('live');
      setError('');
    } catch (err) {
      setItems(demoAnnouncements);
      setError(err instanceof Error ? err.message : 'Could not reach the server');
      setMode('demo');
    }
  }

  useEffect(() => {
    void load();
  }, []);

  return (
    <div className="content">
      <div className="page-head">
        <div>
          <h1>Announcements</h1>
          <p>Published updates from your courses · {items.length} shown</p>
        </div>
        <div className="actions">
          <button type="button" className="btn btn-secondary" onClick={load} disabled={mode === 'loading'}>
            Refresh
          </button>
        </div>
      </div>

      {mode === 'demo' && (
        <div className="banner banner-demo">
          Showing demo announcements — the API is not reachable ({error}).
        </div>
      )}

      {mode === 'loading' && (
        <div className="empty">
          <span className="spinner" />
          <strong style={{ display: 'block', marginTop: 12 }}>Loading announcements…</strong>
        </div>
      )}

      {mode !== 'loading' && (
        <div className="card">
          {items.length === 0 && (
            <div className="empty">
              <strong>No announcements</strong>
              There are no published announcements yet.
            </div>
          )}
          <div className="list">
            {items.map((a) => (
              <article key={a.id} className="list-item">
                <div className="list-item-main">
                  <p className="list-item-title">{a.title}</p>
                  <p className="list-item-meta">Posted {formatDate(a.published_at ?? a.created_at)}</p>
                  <p className="list-item-text">{a.content}</p>
                </div>
                <span className="badge badge-read">Published</span>
              </article>
            ))}
          </div>
        </div>
      )}

      <div className="actions">
        <Link className="btn btn-secondary" href="/dashboard">
          Back to dashboard
        </Link>
      </div>
    </div>
  );
}