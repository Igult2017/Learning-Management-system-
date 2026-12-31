'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { listStudentAssignments, StudentAssignment } from '@/lib/api';

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    pending: 'badge-warning',
    submitted: 'badge-info',
    graded: 'badge-success',
    overdue: 'badge-error',
    draft: 'badge-secondary',
    published: 'badge-success',
    closed: 'badge-default',
  };
  return (
    <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function StudentAssignmentsPage() {
  const [assignments, setAssignments] = useState<StudentAssignment[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<'all' | 'upcoming' | 'submitted' | 'graded' | 'missed'>('all');
  const [searchTerm, setSearchTerm] = useState('');

  useEffect(() => {
    loadAssignments();
  }, []);

  const loadAssignments = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await listStudentAssignments(undefined, 1, 100);
      setAssignments(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load assignments');
    } finally {
      setLoading(false);
    }
  };

  const filteredAssignments = assignments.filter((assignment) => {
    const matchesSearch = assignment.title.toLowerCase().includes(searchTerm.toLowerCase()) ||
      assignment.course_name.toLowerCase().includes(searchTerm.toLowerCase()) ||
      assignment.course_code.toLowerCase().includes(searchTerm.toLowerCase());

    const now = new Date();
    const dueDate = assignment.due_date ? new Date(assignment.due_date) : null;
    const isOverdue = dueDate && dueDate < now && assignment.status !== 'graded';
    const isUpcoming = dueDate && dueDate > now && assignment.status === 'pending';

    let statusMatch = true;
    if (activeTab === 'upcoming') statusMatch = isUpcoming;
    else if (activeTab === 'submitted') statusMatch = assignment.status === 'submitted';
    else if (activeTab === 'graded') statusMatch = assignment.status === 'graded';
    else if (activeTab === 'missed') statusMatch = isOverdue;

    return matchesSearch && statusMatch;
  });

  const getTabCount = (tab: string) => {
    const now = new Date();
    return assignments.filter((a) => {
      const dueDate = a.due_date ? new Date(a.due_date) : null;
      const isOverdue = a.due_date && new Date(a.due_date) < now && a.status !== 'graded';
      const isUpcoming = a.due_date && new Date(a.due_date) > now && a.status === 'pending';

      switch (tab) {
        case 'upcoming': return a.due_date && new Date(a.due_date) > now && a.status === 'pending';
        case 'submitted': return a.status === 'submitted';
        case 'graded': return a.status === 'graded';
        case 'missed': return a.due_date && new Date(a.due_date) < now && a.status !== 'graded';
        default: return true;
      }
    }).length;
  };

  if (loading) {
    return (
      <div className="student-assignments-page">
        <div className="page-header">
          <h1>My Assignments</h1>
          <p>Track and manage all your assignments</p>
        </div>
        <div className="loading">Loading assignments...</div>
      </div>
    );
  }

  return (
    <div className="student-assignments-page">
      <div className="page-header">
        <div className="header-content">
          <h1>My Assignments</h1>
          <p>Track and manage all your assignments</p>
        </div>
        <div className="header-actions">
          <input
            type="text"
            placeholder="Search assignments..."
            value={searchTerm}
            onChange={(e) => setSearchTerm(e.target.value)}
            className="search-input"
          />
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="tabs">
        <button
          className={`tab-btn ${activeTab === 'all' ? 'active' : ''}`}
          onClick={() => setActiveTab('all')}
        >
          All ({assignments.length})
        </button>
        <button
          className={`tab-btn ${activeTab === 'upcoming' ? 'active' : ''}`}
          onClick={() => setActiveTab('upcoming')}
        >
          Upcoming ({getTabCount('upcoming')})
        </button>
        <button
          className={`tab-btn ${activeTab === 'submitted' ? 'active' : ''}`}
          onClick={() => setActiveTab('submitted')}
        >
          Submitted ({getTabCount('submitted')})
        </button>
        <button
          className={`tab-btn ${activeTab === 'graded' ? 'active' : ''}`}
          onClick={() => setActiveTab('graded')}
        >
          Graded ({getTabCount('graded')})
        </button>
        <button
          className={`tab-btn ${activeTab === 'missed' ? 'active' : ''}`}
          onClick={() => setActiveTab('missed')}
        >
          Missed ({getTabCount('missed')})
        </button>
      </div>

      <div className="assignments-list">
        {filteredAssignments.length === 0 ? (
          <div className="empty-state">
            <p>No assignments found.</p>
          </div>
        ) : (
          filteredAssignments.map((assignment) => (
            <article key={assignment.id} className="assignment-card">
              <div className="assignment-header">
                <div className="assignment-course">
                  <span className="course-code">{assignment.course_code}</span>
                  <span className="course-name">{assignment.course_name}</span>
                </div>
                <StatusBadge status={assignment.status} />
              </div>
              <div className="assignment-body">
                <h3>
                  <Link href={`/student/assignments/${assignment.id}`}>
                    {assignment.title}
                  </Link>
                </h3>
                {assignment.description && (
                  <p className="assignment-description">{assignment.description}</p>
                )}
              </div>
              <div className="assignment-footer">
                <div className="assignment-meta">
                  {assignment.max_score && (
                    <span className="meta-item">
                      <span className="meta-label">Max Score:</span>
                      <span>{assignment.max_score}</span>
                    </span>
                  )}
                  {assignment.weight && (
                    <span className="meta-item">
                      <span className="meta-label">Weight:</span>
                      <span>{assignment.weight}%</span>
                    </span>
                  )}
                  {assignment.due_date && (
                    <span className={`meta-item ${new Date(assignment.due_date) < new Date() && assignment.status !== 'graded' ? 'overdue' : ''}`}>
                      <span className="meta-label">Due:</span>
                      <span>{new Date(assignment.due_date).toLocaleDateString()}</span>
                    </span>
                  )}
                </div>
                <div className="assignment-actions">
                  <Link href={`/student/assignments/${assignment.id}`} className="btn btn-primary">
                    View Details
                  </Link>
                </div>
              {assignment.score !== undefined && assignment.status === 'graded' && (
                <div className="grade-summary">
                  <span className="grade-badge">
                    Grade: {assignment.score} / {assignment.max_score}
                  </span>
                </div>
              )}
            </article>
          ))}
        </div>
      </div>
    </div>
  );
}