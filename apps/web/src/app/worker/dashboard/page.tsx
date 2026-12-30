"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  getWorkerDashboard,
  getWorkerProfile,
  listWorkerTasks,
  listWorkerSchedule,
  WorkerDashboard,
  WorkerTask,
  WorkerScheduleItem,
  WorkerProfile,
} from "@/lib/api";

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    pending: "badge-warning",
    in_progress: "badge-info",
    completed: "badge-success",
    cancelled: "badge-error",
  };
  return (
    <span className={`status-badge ${colors[status] || "badge-default"}`}>
      {status.replace("_", " ")}
    </span>
  );
};

const PriorityBadge = ({ priority }: { priority: string }) => {
  const colors: Record<string, string> = {
    low: "badge-default",
    medium: "badge-info",
    high: "badge-warning",
    urgent: "badge-error",
  };
  return (
    <span className={`priority-badge ${colors[priority] || "badge-default"}`}>
      {priority}
    </span>
  );
};

export default function WorkerDashboardPage() {
  const [dashboard, setDashboard] = useState<WorkerDashboard | null>(null);
  const [profile, setProfile] = useState<WorkerProfile | null>(null);
  const [tasks, setTasks] = useState<WorkerTask[]>([]);
  const [schedule, setSchedule] = useState<WorkerScheduleItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<"dashboard" | "tasks" | "schedule" | "profile">("dashboard");

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    try {
      const [dashboardData, profileData, tasksData, scheduleData] = await Promise.all([
        getWorkerDashboard(),
        getWorkerProfile(),
        listWorkerTasks(1, 10),
        listWorkerSchedule(),
      ]);
      setDashboard(dashboardData);
      setProfile(profileData);
      setTasks(tasksData.data);
      setSchedule(scheduleData.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || "Failed to load worker dashboard");
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="worker-dashboard">
        <div className="page-header">
          <h1>Worker Dashboard</h1>
          <p>Your tasks, schedule, and assignments.</p>
        </div>
        <div className="loading">Loading worker dashboard...</div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="worker-dashboard">
        <div className="page-header">
          <h1>Worker Dashboard</h1>
          <p>Your tasks, schedule, and assignments.</p>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  if (!dashboard || !profile) {
    return (
      <div className="worker-dashboard">
        <div className="page-header">
          <h1>Worker Dashboard</h1>
          <p>Your tasks, schedule, and assignments.</p>
        </div>
        <div className="empty-state">
          <p>No worker data available.</p>
        </div>
      </div>
    );
  }

  return (
    <div className="worker-dashboard">
      <div className="page-header">
        <div className="header-content">
          <h1>Worker Dashboard</h1>
          <p>Welcome, {profile.first_name} {profile.last_name}</p>
        </div>
        <div className="header-actions">
          <span className="worker-badge">{profile.role_title || "Worker"}</span>
          {profile.department_name && <span className="department-badge">{profile.department_name}</span>}
        </div>
      </div>

      {/* Navigation Tabs */}
      <div className="worker-tabs">
        <button
          className={`tab-btn ${activeTab === "dashboard" ? "active" : ""}`}
          onClick={() => setActiveTab("dashboard")}
        >
          📊 Dashboard
        </button>
        <button
          className={`tab-btn ${activeTab === "tasks" ? "active" : ""}`}
          onClick={() => setActiveTab("tasks")}
        >
          📋 Tasks ({dashboard.stats.pending_tasks})
        </button>
        <button
          className={`tab-btn ${activeTab === "schedule" ? "active" : ""}`}
          onClick={() => setActiveTab("schedule")}
        >
          📅 Schedule ({dashboard.stats.upcoming_shifts})
        </button>
        <button
          className={`tab-btn ${activeTab === "profile" ? "active" : ""}`}
          onClick={() => setActiveTab("profile")}
        >
          👤 Profile
        </button>
      </div>

      {/* Dashboard Tab */}
      {activeTab === "dashboard" && (
        <div className="dashboard-content">
          <div className="stats-grid">
            <div className="stat-card">
              <h3>Total Tasks</h3>
              <span className="stat-value">{dashboard.stats.total_tasks}</span>
            </div>
            <div className="stat-card">
              <h3>Completed</h3>
              <span className="stat-value success">{dashboard.stats.completed_tasks}</span>
            </div>
            <div className="stat-card">
              <h3>Pending</h3>
              <span className="stat-value warning">{dashboard.stats.pending_tasks}</span>
            </div>
            <div className="stat-card">
              <h3>Upcoming Shifts</h3>
              <span className="stat-value">{dashboard.stats.upcoming_shifts}</span>
            </div>
          </div>

          <div className="dashboard-sections">
            <section className="tasks-section">
              <div className="section-header">
                <h2>Assigned Tasks</h2>
                <Link href="#tasks" className="view-all">View All</Link>
              </div>
              <div className="task-list">
                {dashboard.assigned_tasks.length === 0 ? (
                  <div className="empty-state">No tasks assigned</div>
                ) : (
                  dashboard.assigned_tasks.slice(0, 5).map((task) => (
                    <div key={task.id} className="task-item">
                      <div className="task-info">
                        <h4>{task.title}</h4>
                        {task.description && <p>{task.description}</p>}
                        <div className="task-meta">
                          <StatusBadge status={task.status} />
                          <PriorityBadge priority={task.priority} />
                          {task.due_date && (
                            <span className="due-date">Due: {new Date(task.due_date).toLocaleDateString()}</span>
                          )}
                        </div>
                      </div>
                    </div>
                  ))
                )}
              </div>
            </section>

            <section className="schedule-section">
              <div className="section-header">
                <h2>Upcoming Schedule</h2>
                <Link href="#schedule" className="view-all">View All</Link>
              </div>
              <div className="schedule-list">
                {dashboard.upcoming_schedule.length === 0 ? (
                  <div className="empty-state">No upcoming schedule</div>
                ) : (
                  dashboard.upcoming_schedule.slice(0, 5).map((item) => (
                    <div key={item.id} className="schedule-item">
                      <div className="schedule-time">
                        {new Date(item.start_time).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
                        - {new Date(item.end_time).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}
                      </div>
                      <div className="schedule-info">
                        <h4>{item.title}</h4>
                        <span className="schedule-type">{item.type}</span>
                        {item.location && <p>📍 {item.location}</p>}
                      </div>
                    </div>
                  ))
                )}
              </div>
            </section>
          </div>
        </div>
      )}

      {/* Tasks Tab */}
      {activeTab === "tasks" && (
        <div className="tasks-content">
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Title</th>
                  <th>Description</th>
                  <th>Status</th>
                  <th>Priority</th>
                  <th>Assigned</th>
                  <th>Due Date</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {tasks.length === 0 ? (
                  <tr>
                    <td colSpan={7} className="empty">No tasks found</td>
                  </tr>
                ) : (
                  tasks.map((task) => (
                    <tr key={task.id}>
                      <td>{task.title}</td>
                      <td>{task.description || "-"}</td>
                      <td><StatusBadge status={task.status} /></td>
                      <td><PriorityBadge priority={task.priority} /></td>
                      <td>{new Date(task.assigned_at).toLocaleDateString()}</td>
                      <td>{task.due_date ? new Date(task.due_date).toLocaleDateString() : "-"}</td>
                      <td>
                        <select
                          value={task.status}
                          onChange={(e) => updateTaskStatus(task.id, e.target.value as any)}
                          className="status-select"
                        >
                          <option value="pending">Pending</option>
                          <option value="in_progress">In Progress</option>
                          <option value="completed">Completed</option>
                          <option value="cancelled">Cancelled</option>
                        </select>
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Schedule Tab */}
      {activeTab === "schedule" && (
        <div className="schedule-content">
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Title</th>
                  <th>Type</th>
                  <th>Start Time</th>
                  <th>End Time</th>
                  <th>Location</th>
                  <th>Description</th>
                </tr>
              </thead>
              <tbody>
                {schedule.length === 0 ? (
                  <tr>
                    <td colSpan={6} className="empty">No schedule items</td>
                  </tr>
                ) : (
                  schedule.map((item) => (
                    <tr key={item.id}>
                      <td>{item.title}</td>
                      <td><span className="schedule-type">{item.type}</span></td>
                      <td>{new Date(item.start_time).toLocaleString()}</td>
                      <td>{new Date(item.end_time).toLocaleString()}</td>
                      <td>{item.location || "-"}</td>
                      <td>{item.description || "-"}</td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Profile Tab */}
      {activeTab === "profile" && profile && (
        <div className="profile-content">
          <div className="profile-card">
            <div className="profile-header">
              <div className="profile-avatar">
                {profile.first_name.charAt(0)}{profile.last_name.charAt(0)}
              </div>
              <div className="profile-info">
                <h2>{profile.first_name} {profile.last_name}</h2>
                <p>{profile.email}</p>
                <span className="worker-badge">{profile.role_title || "Worker"}</span>
                {profile.department_name && <span className="department-badge">{profile.department_name}</span>}
              </div>
            </div>
            <div className="profile-details">
              <div className="detail-row">
                <label>Employee Number</label>
                <span>{profile.employee_number}</span>
              </div>
              <div className="detail-row">
                <label>Phone</label>
                <span>{profile.phone || "Not provided"}</span>
              </div>
              <div className="detail-row">
                <label>Hire Date</label>
                <span>{new Date(profile.hire_date).toLocaleDateString()}</span>
              </div>
              <div className="detail-row">
                <label>Status</label>
                <span><StatusBadge status={profile.status} /></span>
              </div>
              {profile.address && (
                <div className="detail-row">
                  <label>Address</label>
                  <span>{profile.address}</span>
                </div>
              )}
              {profile.emergency_contact && (
                <div className="detail-row">
                  <label>Emergency Contact</label>
                  <span>{profile.emergency_contact} - {profile.emergency_phone}</span>
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

async function updateTaskStatus(taskId: string, status: string) {
  try {
    const { updateWorkerTask } = await import("@/lib/api");
    await updateWorkerTask(taskId, { status });
    // Refresh would be better but keeping simple for now
  } catch (err) {
    console.error("Failed to update task status:", err);
  }
}