'use client';

import Link from 'next/link';
import { useEffect, useState } from 'react';
import {
  listNotifications,
  markAllNotificationsRead,
  markNotificationRead,
  type Notification,
} from '@/lib/api';
import { demoNotifications } from '@/lib/demo';

type Mode = 'loading' | 'live' | 'demo';

function formatDate(iso: string) {
  try {
    return new Date(iso).toLocaleString(undefined, {
      month: 'short',
      day: 'numeric',
      year: 'numeric',
      hour: 'numeric',
      minute: '2-digit',
    });
  } catch {
    return iso;
  }
}

export default function NotificationsPage() {
  const [mode, setMode] = useState<Mode>('loading');
  const [items, setItems] = useState<Notification[]>([]);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const res = await listNotifications(1, 50);
      setItems(res.items);
      setMode('live');
      setError('');
    } catch (err) {
      setItems(demoNotifications);
      setError(err instanceof Error ? err.message : 'Could not reach the server');
      setMode('demo');
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleRead(id: string) {
    setBusy(true);
    try {
      await markNotificationRead(id);
      setItems((prev) => prev.map((n) => (n.id === id ? { ...n, is_read: true, read_at: new Date().toISOString() } : n)));
    } catch {
      await load();
    } finally {
      setBusy(false);
    }
  }

  async function handleMarkAll() {
    setBusy(true);
    try {
      await markAllNotificationsRead();
      setItems((prev) => prev.map((n) => ({ ...n, is_read: true, read_at: new Date().toISOString() })));
    } catch {
      await load();
    } finally {
      setBusy(false);
    }
  }

  const unread = items.filter((n) => !n.is_read).length;

  return (
    <div className="content">
      <div className="page-head">
        <div>
          <h1>Notifications</h1>
          <p>
            {unread > 0 ? `${unread} unread` : 'You have no unread notifications'} · {items.length} total
          </p>
        </div>
        <div className="actions">
          <button type="button" className="btn-secondary btn" onClick={handleMarkAll} disabled={busy || unread === 0}>
            Mark all as read
          </button>
          <button type="button" className="btn btn-secondary" onClick={load} disabled={busy}>
            Refresh
          </button>
        </div>
      </div>

      {mode === 'demo' && (
        <div className="banner banner-demo">
          Showing demo notifications — the API is not reachable ({error}).
        </div>
      )}

      {mode === 'loading' && (
        <div className="empty">
          <span className="spinner" />
          <strong style={{ display: 'block', marginTop: 12 }}>Loading notifications…</strong>
        </div>
      )}

      {mode !== 'loading' && (
        <div className="card">
          {items.length === 0 && (
            <div className="empty">
              <strong>No notifications</strong>
              You&apos;re all caught up.
            </div>
          )}
          <div className="list">
            {items.map((n) => (
              <div key={n.id} className={`list-item ${n.is_read ? '' : 'unread'}`}>
                <div className="list-item-main">
                  <p className="list-item-title">{n.title}</p>
                  <p className="list-item-meta">
                    {n.notification_type} · {formatDate(n.created_at)}
                  </p>
                  <p className="list-item-text">{n.message}</p>
                </div>
                {n.is_read ? (
                  <span className="badge badge-read">Read</span>
                ) : (
                  <button
                    type="button"
                    className="btn btn-secondary"
                    disabled={busy}
                    onClick={() => handleRead(n.id)}
                  >
                    Mark read
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}