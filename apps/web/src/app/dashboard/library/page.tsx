'use client';

import Link from 'next/link';
import { useEffect, useState } from 'react';
import { fileDownloadUrl, listFiles, type StoredFile } from '@/lib/api';
import { demoFiles } from '@/lib/demo';

type Mode = 'loading' | 'live' | 'demo';

function formatSize(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatDate(iso: string) {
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

function ext(file: StoredFile) {
  return (file.file_name.split('.').pop() ?? 'FILE').toUpperCase();
}

export default function LibraryPage() {
  const [mode, setMode] = useState<Mode>('loading');
  const [items, setItems] = useState<StoredFile[]>([]);
  const [error, setError] = useState('');
  const [downloading, setDownloading] = useState<string | null>(null);

  async function load() {
    try {
      const res = await listFiles(1, 50);
      setItems(res.items);
      setMode('live');
      setError('');
    } catch (err) {
      setItems(demoFiles);
      setError(err instanceof Error ? err.message : 'Could not reach the server');
      setMode('demo');
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleDownload(id: string, name: string) {
    setDownloading(id);
    try {
      const url = await fileDownloadUrl(id);
      window.open(url, '_blank', 'noopener,noreferrer');
    } catch {
      setError('Could not create a download link.');
    } finally {
      setDownloading(null);
    }
    void name;
  }

  return (
    <div className="content">
      <div className="page-head">
        <div>
          <h1>Library</h1>
          <p>Course documents and resources · {items.length} files</p>
        </div>
        <div className="actions">
          <button type="button" className="btn btn-secondary" onClick={load} disabled={mode === 'loading'}>
            Refresh
          </button>
        </div>
      </div>

      {mode === 'demo' && (
        <div className="banner banner-demo">
          Showing demo library files — the API is not reachable ({error}).
        </div>
      )}

      {mode === 'loading' && (
        <div className="empty">
          <span className="spinner" />
          <strong style={{ display: 'block', marginTop: 12 }}>Loading library…</strong>
        </div>
      )}

      {mode !== 'loading' && (
        <div className="card">
          {items.length === 0 && (
            <div className="empty">
              <strong>The library is empty</strong>
              No files are available yet.
            </div>
          )}
          <div className="list">
            {items.map((f) => (
              <div key={f.id} className="file-row">
                <div className="file-icon">{ext(f)}</div>
                <div className="file-meta">
                  <p className="file-name">{f.file_name}</p>
                  <p className="file-sub">
                    {formatSize(f.file_size)} · {formatDate(f.created_at)}
                    {f.reference_type ? ` · ${f.reference_type}` : ''}
                  </p>
                </div>
                <button
                  type="button"
                  className="btn btn-secondary"
                  disabled={downloading === f.id}
                  onClick={() => handleDownload(f.id, f.file_name)}
                >
                  {downloading === f.id ? 'Preparing…' : 'Download'}
                </button>
              </div>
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