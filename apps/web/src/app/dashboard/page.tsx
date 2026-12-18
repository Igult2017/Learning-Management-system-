'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { defaultSiteContent } from '@/config/siteContent';

interface DeadlineInfo {
  id: string;
  title: string;
  description: string | null;
  deadline_type: string;
  course_name: string;
  due_date: string;
  is_active: boolean;
  reminder_schedule: Array<{
    before_minutes: number;
    notification_type: string;
    is_sent: boolean;
  }>;
}

interface UpcomingDeadlinesResponse {
  success: boolean;
  data: DeadlineInfo[];
}

export default function DashboardPage() {
  const [deadlines, setDeadlines] = useState<DeadlineInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetchUpcomingDeadlines();
  }, []);

  const fetchUpcomingDeadlines = async () => {
    try {
      setLoading(true);
      const response = await fetch('/api/student/upcoming-deadlines?days=30');
      if (!response.ok) {
        throw new Error('Failed to fetch deadlines');
      }
      const data: UpcomingDeadlinesResponse = await response.json();
      if (data.success) {
        setDeadlines(data.data);
      } else {
        setError('Failed to load deadlines');
      }
    } catch (err) {
      setError('Failed to load deadlines');
    } finally {
      setLoading(false);
    }
  };

  const formatDate = (dateString: string) => {
    const date = new Date(dateString);
    const now = new Date();
    const diffTime = date.getTime() - now.getTime();
    const diffDays = Math.ceil(diffTime / (1000 * 60 * 60 * 24));
    
    if (diffDays < 0) return { text: 'Overdue', className: 'overdue' };
    if (diffDays === 0) return { text: 'Due Today', className: 'due-today' };
    if (diffDays === 1) return { text: 'Due Tomorrow', className: 'due-soon' };
    if (diffDays <= 7) return { text: `${diffDays} days left`, className: 'due-week' };
    return { text: date.toLocaleDateString(), className: 'due-later' };
  };

  const getTypeColor = (type: string) => {
    switch (type) {
      case 'Assignment': return 'bg-blue-100 text-blue-800';
      case 'Examination': return 'bg-red-100 text-red-800';
      case 'Quiz': return 'bg-yellow-100 text-yellow-800';
      default: return 'bg-gray-100 text-gray-800';
    }
  };

  return (
    <div className="dashboard-page">
      <Header config={defaultSiteContent.header} />
      <main className="dashboard-main">
        <div className="container">
          {/* Page Header */}
          <div className="dashboard-header">
            <h1 className="font-size-large futura-heavy">My Dashboard</h1>
            <p className="futura-book">Track your upcoming deadlines and progress</p>
          </div>

          {/* Stats Cards */}
          <div className="stats-grid">
            <div className="stat-card">
              <div className="stat-value">{deadlines.filter(d => {
                const diff = new Date(d.due_date).getTime() - Date.now();
                return diff < 0;
              }).length}</div>
              <div className="stat-label">Overdue</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{deadlines.filter(d => {
                const diff = new Date(d.due_date).getTime() - Date.now();
                const days = Math.ceil(diff / (1000 * 60 * 60 * 24));
                return days >= 0 && days <= 1;
              }).length}</div>
              <div className="stat-label">Due Today/Tomorrow</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{deadlines.filter(d => {
                const diff = new Date(d.due_date).getTime() - Date.now();
                const days = Math.ceil(diff / (1000 * 60 * 60 * 24));
                return days > 1 && days <= 7;
              }).length}</div>
              <div className="stat-label">This Week</div>
            </div>
            <div className="stat-card">
              <div className="stat-value">{deadlines.length}</div>
              <div className="stat-label">Total Upcoming</div>
            </div>
          </div>

          {/* Upcoming Deadlines */}
          <section className="dashboard-section">
            <div className="section-header">
              <h2 className="font-size-medium futura-heavy">Upcoming Deadlines</h2>
              <p className="futura-book">Sorted by due date - closest first</p>
            </div>

            {loading ? (
              <div className="loading-state">Loading deadlines...</div>
            ) : error ? (
              <div className="error-state">{error}</div>
            ) : deadlines.length === 0 ? (
              <div className="empty-state">
                <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" className="empty-icon">
                  <circle cx="12" cy="12" r="10"/>
                  <polyline points="12 6 12 12 16 14"/>
                </svg>
                <h3>No upcoming deadlines</h3>
                <p>You're all caught up! Enjoy your free time.</p>
              </div>
            ) : (
              <div className="deadlines-list">
                {deadlines.map((deadline) => {
                  const dateInfo = formatDate(deadline.due_date);
                  return (
                    <article key={deadline.id} className="deadline-card">
                      <div className="deadline-card-main">
                        <div className="deadline-type" style={{backgroundColor: getTypeColor(deadline.deadline_type).includes('blue') ? '#dbeafe' : getTypeColor(deadline.deadline_type).includes('red') ? '#fee2e2' : '#fef9c3'}}>
                          <span className={`deadline-type-badge ${getTypeColor(deadline.deadline_type)}`}>{deadline.deadline_type}</span>
                        </div>
                        <div className="deadline-info">
                          <h3 className="deadline-title">{deadline.title}</h3>
                          <p className="deadline-course">{deadline.course_name}</p>
                          {deadline.description && <p className="deadline-description">{deadline.description}</p>}
                        </div>
                        <div className="deadline-due">
                          <span className={`due-date ${dateInfo.className}`}>
                            {dateInfo.text}
                          </span>
                          <time className="due-datetime">{new Date(deadline.due_date).toLocaleString()}</time>
                        </div>
                      </div>
                      <div className="deadline-actions">
                        <Link href={`/courses/${deadline.id}`} className="cmp-button blue-solid">
                          View Details
                        </Link>
                      </div>
                    </article>
                  );
                })}
              </div>
            )}
          </section>
        </div>
      </main>
      <Footer config={defaultSiteContent.footer} />
    </div>
  );
}

// Re-export Header and Footer from ui components
import Header from '@/components/ui/Header';
import Footer from '@/components/ui/Footer';

// Styles
const style = document.createElement('style');
style.textContent = `
  .dashboard-page {
    min-height: 100vh;
  }
  .dashboard-main {
    padding: 32px 0 64px;
  }
  .dashboard-header {
    margin-bottom: 32px;
  }
  .dashboard-header h1 {
    margin-bottom: 8px;
    color: #001731;
  }
  .dashboard-header p {
    color: #757575;
  }
  .stats-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 24px;
    margin-bottom: 40px;
  }
  .stat-card {
    background: white;
    border: 1px solid #e8e8e8;
    border-radius: 12px;
    padding: 24px;
    text-align: center;
  }
  .stat-value {
    font-size: 42px;
    font-weight: 700;
    color: #001731;
    line-height: 1;
    margin-bottom: 8px;
  }
  .stat-label {
    font-size: 14px;
    color: #757575;
    font-weight: 500;
  }
  .dashboard-section {
    background: white;
    border: 1px solid #e8e8e8;
    border-radius: 12px;
    overflow: hidden;
  }
  .section-header {
    padding: 24px;
    border-bottom: 1px solid #e8e8e8;
  }
  .section-header h2 {
    margin-bottom: 4px;
    color: #001731;
  }
  .section-header p {
    color: #757575;
    font-size: 14px;
  }
  .loading-state, .error-state, .empty-state {
    padding: 60px 24px;
    text-align: center;
    color: #757575;
  }
  .empty-icon {
    color: #ccc;
    margin-bottom: 16px;
  }
  .empty-state h3 {
    margin-bottom: 8px;
    color: #001731;
  }
  .deadlines-list {
    padding: 8px;
  }
  .deadline-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 20px;
    border-bottom: 1px solid #f0f0f0;
    gap: 16px;
    transition: background 0.2s;
  }
  .deadline-card:last-child {
    border-bottom: none;
  }
  .deadline-card:hover {
    background: #fafafa;
  }
  .deadline-card-main {
    display: flex;
    align-items: center;
    gap: 16px;
    flex: 1;
    min-width: 0;
  }
  .deadline-type {
    width: 48px;
    height: 48px;
    border-radius: 10px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .deadline-type-badge {
    font-size: 11px;
    font-weight: 600;
    padding: 4px 8px;
    border-radius: 4px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .bg-blue-100.text-blue-800 { background: #dbeafe; color: #1e40af; }
  .bg-red-100.text-red-800 { background: #fee2e2; color: #991b1b; }
  .bg-yellow-100.text-yellow-800 { background: #fef9c3; color: #854d0e; }
  .bg-gray-100.text-gray-800 { background: #f1f1f1; color: #374151; }
  .deadline-info {
    flex: 1;
    min-width: 0;
  }
  .deadline-title {
    font-size: 16px;
    font-weight: 600;
    color: #001731;
    margin-bottom: 4px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .deadline-course {
    font-size: 13px;
    color: #0070f0;
    font-weight: 500;
    margin-bottom: 4px;
  }
  .deadline-description {
    font-size: 13px;
    color: #757575;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .deadline-due {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
    min-width: 140px;
  }
  .due-date {
    font-size: 13px;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: 6px;
    white-space: nowrap;
  }
  .due-date.overdue { background: #fee2e2; color: #991b1b; }
  .due-date.due-today { background: #fee2e2; color: #991b1b; }
  .due-date.due-soon { background: #fef9c3; color: #854d0e; }
  .due-date.due-week { background: #dbeafe; color: #1e40af; }
  .due-date.due-later { background: #f1f1f1; color: #757575; }
  .due-datetime {
    font-size: 11px;
    color: #a7a7a7;
  }
  .deadline-actions {
    flex-shrink: 0;
  }
  .deadline-actions .cmp-button {
    font-size: 13px;
    padding: 10px 20px;
  }
  @media (max-width: 768px) {
    .deadline-card {
      flex-direction: column;
      align-items: flex-start;
    }
    .deadline-due {
      width: 100%;
      justify-content: space-between;
      flex-direction: row;
      align-items: center;
    }
    .deadline-actions {
      width: 100%;
    }
    .deadline-actions .cmp-button {
      width: 100%;
    }
  }
`;
document.head.appendChild(style);