'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listDiscussionSettings,
  createDiscussionSettings,
  updateDiscussionSettings,
  DiscussionSettings,
  DiscussionSettingsCreateData,
} from '@/lib/api';

export default function DiscussionSettingsPage() {
  const [settings, setSettings] = useState<DiscussionSettings[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<DiscussionSettingsCreateData>({
    course_id: '',
    lesson_id: '',
    allow_student_edit: false,
    edit_deadline_hours: '',
    max_replies_per_student: '',
    auto_lock_after_deadline: false,
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const res = await listDiscussionSettings('');
      setSettings(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load discussion settings');
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      await createDiscussionSettings(formData);
      setSuccess('Discussion settings created successfully!');
      setShowCreate(false);
      setFormData({
        course_id: '',
        lesson_id: '',
        allow_student_edit: false,
        edit_deadline_hours: '',
        max_replies_per_student: '',
        auto_lock_after_deadline: false,
      });
      loadSettings();
    } catch (err: any) {
      setError(err.message || 'Failed to create discussion settings');
      setLoading(false);
    }
  };

  const handleChange = (key: keyof DiscussionSettingsCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleToggle = (key: keyof DiscussionSettingsCreateData) => {
    setFormData({ ...formData, [key]: !formData[key] });
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Discussion Settings</h1>
        </div>
        <div className="loading">Loading settings...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Discussion Settings</h1>
          <p>
            Configure discussion settings for lessons. Control reply limits,
            editing permissions, and auto-lock behavior.
          </p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => setShowCreate(true)}>
            <span>+</span> Create Settings
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create Discussion Settings</h2>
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
                <label>Lesson ID (optional)</label>
                <input
                  type="text"
                  name="lesson_id"
                  value={formData.lesson_id}
                  onChange={(e) => handleChange('lesson_id', e.target.value)}
                  placeholder="e.g. lesson-1"
                />
              </div>
              <div className="form-group">
                <label>Allow Student Edit</label>
                <input
                  type="checkbox"
                  name="allow_student_edit"
                  checked={formData.allow_student_edit}
                  onChange={() => handleToggle('allow_student_edit')}
                />
                <p className="hint">
                  Allow students to edit their posts before the deadline.
                </p>
              </div>
              <div className="form-group">
                <label>Edit Deadline Hours</label>
                <input
                  type="number"
                  name="edit_deadline_hours"
                  value={formData.edit_deadline_hours}
                  onChange={(e) => handleChange('edit_deadline_hours', e.target.value)}
                  min="0"
                  placeholder="Hours before deadline when editing stops"
                />
              </div>
              <div className="form-group">
                <label>Max Replies Per Student</label>
                <input
                  type="number"
                  name="max_replies_per_student"
                  value={formData.max_replies_per_student}
                  onChange={(e) =>
                    handleChange('max_replies_per_student', e.target.value)
                  }
                  min="0"
                  placeholder="Max replies per student"
                />
              </div>
              <div className="form-group">
                <label>Auto-Lock After Deadline</label>
                <input
                  type="checkbox"
                  name="auto_lock_after_deadline"
                  checked={formData.auto_lock_after_deadline}
                  onChange={() => handleToggle('auto_lock_after_deadline')}
                />
                <p className="hint">
                  Automatically lock the discussion after the deadline passes.
                </p>
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary" disabled={loading}>
                {loading ? 'Creating...' : 'Create Settings'}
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
              <th>Lesson ID</th>
              <th>Allow Edit</th>
              <th>Max Replies</th>
              <th>Auto-Lock</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {settings.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No discussion settings found. Create settings to configure
                  discussion behavior for your lessons.
                </td>
              </tr>
            ) : (
              settings.map((s) => (
                <tr key={s.id}>
                  <td>{s.course_id}</td>
                  <td>{s.lesson_id || 'All lessons'}</td>
                  <td>
                    <span
                      className={`badge ${
                        s.allow_student_edit ? 'badge-success' : 'badge-secondary'
                      }`}
                    >
                      {s.allow_student_edit ? 'Yes' : 'No'}
                    </span>
                  </td>
                  <td>{s.max_replies_per_student || 'Unlimited'}</td>
                  <td>
                    <span
                      className={`badge ${
                        s.auto_lock_after_deadline
                          ? 'badge-success'
                          : 'badge-secondary'
                      }`}
                    >
                      {s.auto_lock_after_deadline ? 'Yes' : 'No'}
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
