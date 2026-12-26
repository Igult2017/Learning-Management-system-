'use client';

import { useEffect, useState } from 'react';
import { listAIUsageLogs, AIUsageLog } from '@/lib/api';

export default function AIUsagePage() {
  const [logs, setLogs] = useState<AIUsageLog[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadLogs();
  }, []);

  const loadLogs = async () => {
    try {
      const res = await listAIUsageLogs(1, 50);
      setLogs(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load AI usage logs');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>AI Usage Logs</h1>
        </div>
        <div className="loading">Loading AI usage logs...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>AI Usage Logs</h1>
          <p>
            Monitor AI provider usage across question generation, bulk marking,
            and practice exercises.
          </p>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Instructor</th>
              <th>Provider</th>
              <th>Operation</th>
              <th>Tokens</th>
              <th>Cost Estimate</th>
              <th>Date</th>
            </tr>
          </thead>
          <tbody>
            {logs.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No AI usage logged yet.
                </td>
              </tr>
            ) : (
              logs.map((log) => (
                <tr key={log.id}>
                  <td>{log.instructor_id}</td>
                  <td>
                    <span className={`badge badge-provider-${log.provider_type}`}>
                      {log.provider_type.toUpperCase()}
                    </span>
                  </td>
                  <td>{log.operation_type.replace(/_/g, ' ')}</td>
                  <td>{log.tokens_used}</td>
                  <td>${log.cost_estimate.toFixed(4)}</td>
                  <td>{new Date(log.created_at).toLocaleDateString()}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
