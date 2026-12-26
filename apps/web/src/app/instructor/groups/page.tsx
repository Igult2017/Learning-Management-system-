'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listGroups,
  createGroup,
  Group,
  GroupCreateData,
} from '@/lib/api';

export default function GroupsPage() {
  const [groups, setGroups] = useState<Group[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<GroupCreateData>({
    course_id: '',
    lesson_id: '',
    name: '',
    description: '',
    max_members: 5,
    is_auto_enroll: false,
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadGroups();
  }, []);

  const loadGroups = async () => {
    try {
      const res = await listGroups(undefined, 1, 50);
      setGroups(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load groups');
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      await createGroup(formData);
      setSuccess('Group created successfully!');
      setShowCreate(false);
      setFormData({
        course_id: '',
        lesson_id: '',
        name: '',
        description: '',
        max_members: 5,
        is_auto_enroll: false,
      });
      loadGroups();
    } catch (err: any) {
      setError(err.message || 'Failed to create group');
      setLoading(false);
    }
  };

  const handleChange = (key: keyof GroupCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Groups</h1>
        </div>
        <div className="loading">Loading groups...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Groups</h1>
          <p>
            Create and manage student groups/teams for collaborative learning.
            Group members can participate in group discussions and complete
            assignments together.
          </p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => setShowCreate(true)}>
            <span>+</span> Create Group
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create New Group</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Group Name</label>
                <input
                  type="text"
                  name="name"
                  value={formData.name}
                  onChange={(e) => handleChange('name', e.target.value)}
                  placeholder="e.g. Team Alpha"
                  required
                />
              </div>
              <div className="form-group">
                <label>Description</label>
                <textarea
                  name="description"
                  value={formData.description}
                  onChange={(e) => handleChange('description', e.target.value)}
                  rows={3}
                  placeholder="Describe this group..."
                />
              </div>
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
                <label>Max Members</label>
                <input
                  type="number"
                  name="max_members"
                  value={formData.max_members}
                  onChange={(e) =>
                    handleChange('max_members', parseInt(e.target.value) || 5)
                  }
                  min="1"
                  max="50"
                  required
                />
              </div>
              <div className="form-group">
                <label>Auto-Enroll Students</label>
                <input
                  type="checkbox"
                  name="is_auto_enroll"
                  checked={formData.is_auto_enroll}
                  onChange={() =>
                    handleChange(
                      'is_auto_enroll',
                      String(!formData.is_auto_enroll)
                    )
                  }
                />
                <p className="hint">
                  Automatically assign students to this group.
                </p>
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary" disabled={loading}>
                {loading ? 'Creating...' : 'Create Group'}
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
              <th>Name</th>
              <th>Description</th>
              <th>Course</th>
              <th>Max Members</th>
              <th>Auto-Enroll</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {groups.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No groups found. Create your first group to organize students
                  into teams.
                </td>
              </tr>
            ) : (
              groups.map((group) => (
                <tr key={group.id}>
                  <td>
                    <Link
                      href={`/instructor/groups/${group.id}`}
                      className="group-name-link"
                    >
                      {group.name}
                    </Link>
                  </td>
                  <td>{group.description || 'No description'}</td>
                  <td>{group.course_id}</td>
                  <td>{group.max_members}</td>
                  <td>
                    <span
                      className={`badge ${
                        group.is_auto_enroll ? 'badge-success' : 'badge-secondary'
                      }`}
                    >
                      {group.is_auto_enroll ? 'Yes' : 'No'}
                    </span>
                  </td>
                  <td className="actions">
                    <Link
                      href={`/instructor/groups/${group.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      Manage
                    </Link>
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
