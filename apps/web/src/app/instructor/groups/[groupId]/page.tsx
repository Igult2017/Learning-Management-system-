'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  getGroup,
  listGroupMembers,
  addGroupMember,
  removeGroupMember,
  listGroupDiscussions,
  Group,
  GroupMember,
  GroupDiscussion,
  GroupMemberCreateData,
} from '@/lib/api';

export default function GroupDetailPage({
  params,
}: {
  params: { groupId: string };
}) {
  const [group, setGroup] = useState<Group | null>(null);
  const [members, setMembers] = useState<GroupMember[]>([]);
  const [discussions, setDiscussions] = useState<GroupDiscussion[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showAddMember, setShowAddMember] = useState(false);
  const [newMemberId, setNewMemberId] = useState('');

  useEffect(() => {
    loadGroup();
    loadMembers();
    loadDiscussions();
  }, [params.groupId]);

  const loadGroup = async () => {
    try {
      const res = await getGroup(params.groupId);
      setGroup(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load group');
    } finally {
      setLoading(false);
    }
  };

  const loadMembers = async () => {
    try {
      const res = await listGroupMembers(params.groupId);
      setMembers(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load members');
    }
  };

  const loadDiscussions = async () => {
    try {
      const res = await listGroupDiscussions(params.groupId);
      setDiscussions(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load discussions');
    }
  };

  const handleAddMember = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newMemberId) {
      setError('Please enter a student ID');
      return;
    }
    try {
      await addGroupMember(params.groupId, {
        student_id: newMemberId,
      });
      setNewMemberId('');
      loadMembers();
    } catch (err: any) {
      setError(err.message || 'Failed to add member');
    }
  };

  const handleRemoveMember = async (studentId: string) => {
    try {
      await removeGroupMember(params.groupId, studentId);
      loadMembers();
    } catch (err: any) {
      setError(err.message || 'Failed to remove member');
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Group Details</h1>
        </div>
        <div className="loading">Loading group...</div>
      </div>
    );
  }

  if (!group) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Group Details</h1>
        </div>
        {error && <div className="alert alert-error">{error}</div>}
        <a href="/instructor/groups" className="btn btn-primary">
          Back to Groups
        </a>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>{group.name}</h1>
          <p>{group.description || 'No description'}</p>
        </div>
        <div className="header-actions">
          <Link href="/instructor/groups" className="btn btn-secondary">
            Back to Groups
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="group-details">
        <div className="detail-card">
          <h3>Group Information</h3>
          <div className="detail-row">
            <span className="detail-label">Name:</span>
            <span>{group.name}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Course ID:</span>
            <span>{group.course_id}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Lesson ID:</span>
            <span>{group.lesson_id || 'Not assigned'}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Max Members:</span>
            <span>{group.max_members}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Auto-Enroll:</span>
            <span
              className={`badge ${
                group.is_auto_enroll ? 'badge-success' : 'badge-secondary'
              }`}
            >
              {group.is_auto_enroll ? 'Yes' : 'No'}
            </span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Members:</span>
            <span>{members.length} / {group.max_members}</span>
          </div>
        </div>
      </div>

      <section className="members-section">
        <div className="section-header">
          <h2>Group Members ({members.length})</h2>
          <button
            className="btn btn-primary"
            onClick={() => setShowAddMember(true)}
          >
            Add Member
          </button>
        </div>

        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Student ID</th>
                <th>Role</th>
                <th>Joined</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {members.length === 0 ? (
                <tr>
                  <td colSpan={4} className="empty">
                    No members in this group yet.
                  </td>
                </tr>
              ) : (
                members.map((m) => (
                  <tr key={m.id}>
                    <td>{m.student_id}</td>
                    <td>
                      <span className={`badge badge-role-${m.role}`}>
                        {m.role}
                      </span>
                    </td>
                    <td>{new Date(m.joined_at).toLocaleDateString()}</td>
                    <td>
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={() => handleRemoveMember(m.student_id)}
                      >
                        Remove
                      </button>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </section>

      {showAddMember && (
        <div className="create-card">
          <h2>Add Member</h2>
          <form onSubmit={handleAddMember} className="create-form">
            <div className="form-group">
              <label>Student ID</label>
              <input
                type="text"
                name="student_id"
                value={newMemberId}
                onChange={(e) => setNewMemberId(e.target.value)}
                placeholder="e.g. STU001"
                required
              />
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Add Member
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={() => setShowAddMember(false)}
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      <section className="discussions-section">
        <div className="section-header">
          <h2>Group Discussions ({discussions.length})</h2>
          <Link
            href={`/instructor/groups/${group.id}/discussions/create`}
            className="btn btn-primary"
          >
            Create Discussion
          </Link>
        </div>

        <div className="discussions-list">
          {discussions.length === 0 ? (
            <div className="empty-state">
              <p>No discussions in this group yet.</p>
            </div>
          ) : (
            discussions.map((d) => (
              <div key={d.id} className="discussion-card">
                <div className="discussion-info">
                  <h4>{d.title}</h4>
                  <p>{d.description || 'No description'}</p>
                </div>
                <div className="discussion-meta">
                  <span className={`badge ${
                    d.is_enabled ? 'badge-success' : 'badge-secondary'
                  }`}>
                    {d.is_enabled ? 'Enabled' : 'Disabled'}
                  </span>
                  {d.lock_after_deadline && (
                    <span className="badge badge-warning">Auto-lock</span>
                  )}
                </div>
                <div className="discussion-actions">
                  <Link
                    href={`/instructor/groups/${group.id}/discussions/${d.id}`}
                    className="btn btn-sm btn-primary"
                  >
                    View
                  </Link>
                </div>
              </div>
            ))
          )}
        </div>
      </section>
    </div>
  );
}
