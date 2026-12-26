'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listLatePenalties,
  createLatePenalty,
  LatePenalty,
  LatePenaltyCreateData,
} from '@/lib/api';

export default function LatePenaltiesPage() {
  const [penalties, setPenalties] = useState<LatePenalty[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<LatePenaltyCreateData>({
    course_id: '',
    assignment_id: '',
    penalty_type: 'points_per_day',
    penalty_value: '0',
    max_penalty_percent: '',
    grace_period_hours: '',
    is_enabled: false,
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadPenalties();
  }, []);

  const loadPenalties = async () => {
    try {
      const res = await listLatePenalties('');
      setPenalties(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load penalties');
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      await createLatePenalty(formData);
      setSuccess('Late penalty created successfully!');
      setShowCreate(false);
      setFormData({
        course_id: '',
        assignment_id: '',
        penalty_type: 'points_per_day',
        penalty_value: '0',
        max_penalty_percent: '',
        grace_period_hours: '',
        is_enabled: false,
      });
      loadPenalties();
    } catch (err: any) {
      setError(err.message || 'Failed to create late penalty');
      setLoading(false);
    }
  };

  const handleChange = (key: keyof LatePenaltyCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleToggle = (key: keyof LatePenaltyCreateData) => {
    setFormData({ ...formData, [key]: !formData[key] });
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Late Penalties</h1>
        </div>
        <div className="loading">Loading penalties...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Late Penalties</h1>
          <p>
            Configure late submission penalties for assignments. Set automatic
            point deductions for late submissions.
          </p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => setShowCreate(true)}>
            <span>+</span> Create Penalty
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create Late Penalty</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Course ID</label>
                <input
                  type="text"
                  name="course_id"
                  value={formData.course_id}
                  onChange={(e) => handleChange('course_id', e.target.value)}
                  placeholder="e.g. CS101"
                  required
                />
              </div>
              <div className="form-group">
                <label>Assignment ID (optional)</label>
                <input
                  type="text"
                  name="assignment_id"
                  value={formData.assignment_id}
                  onChange={(e) => handleChange('assignment_id', e.target.value)}
                  placeholder="Apply to specific assignment (optional)"
                />
              </div>
              <div className="form-group">
                <label>Penalty Type</label>
                <select
                  name="penalty_type"
                  value={formData.penalty_type}
                  onChange={(e) =>
                    handleChange('penalty_type', e.target.value as any)
                  }
                >
                  <option value="points_per_day">Points Per Day</option>
                  <option value="percentage_per_day">Percentage Per Day</option>
                  <option value="flat_amount">Flat Amount</option>
                </select>
              </div>
              <div className="form-group">
                <label>Penalty Value</label>
                <input
                  type="number"
                  name="penalty_value"
                  value={formData.penalty_value}
                  onChange={(e) => handleChange('penalty_value', e.target.value)}
                  min="0"
                  step="0.1"
                  placeholder="0"
                  required
                />
                <p className="hint">
                  Points or percentage deducted per day late.
                </p>
              </div>
              <div className="form-group">
                <label>Max Penalty Percent (optional)</label>
                <input
                  type="number"
                  name="max_penalty_percent"
                  value={formData.max_penalty_percent}
                  onChange={(e) =>
                    handleChange('max_penalty_percent', e.target.value)
                  }
                  min="0"
                  max="100"
                  placeholder="e.g. 50"
                />
              </div>
              <div className="form-group">
                <label>Grace Period Hours (optional)</label>
                <input
                  type="number"
                  name="grace_period_hours"
                  value={formData.grace_period_hours}
                  onChange={(e) => handleChange('grace_period_hours', e.target.value)}
                  min="0"
                  placeholder="Grace period in hours"
                />
              </div>
              <div className="form-group">
                <label>Enabled</label>
                <input
                  type="checkbox"
                  name="is_enabled"
                  checked={formData.is_enabled}
                  onChange={() => handleToggle('is_enabled')}
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary" disabled={loading}>
                {loading ? 'Creating...' : 'Create Penalty'}
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={() => setShowCreate(false)}
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Course ID</th>
              <th>Assignment ID</th>
              <th>Penalty Type</th>
              <th>Value</th>
              <th>Max %</th>
              <th>Grace Hours</th>
              <th>Enabled</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {penalties.length === 0 ? (
              <tr>
                <td colSpan={8} className="empty">
                  No late penalties found. Create a penalty to automatically
                  deduct points for late submissions.
                </td>
              </tr>
            ) : (
              penalties.map((p) => (
                <tr key={p.id}>
                  <td>{p.course_id}</td>
                  <td>{p.assignment_id || 'All assignments'}</td>
                  <td>{p.penalty_type.replace(/_/g, ' ')}</td>
                  <td>{p.penalty_value}</td>
                  <td>{p.max_penalty_percent || 'N/A'}%</td>
                  <td>{p.grace_period_hours || 'None'}h</td>
                  <td>
                    <span
                      className={`badge ${
                        p.is_enabled ? 'badge-success' : 'badge-secondary'
                      }`}
                    >
                      {p.is_enabled ? 'Enabled' : 'Disabled'}
                    </span>
                  </td>
                  <td>
                    <button className="btn btn-sm btn-outline">Edit</button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
