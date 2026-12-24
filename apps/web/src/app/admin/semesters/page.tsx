"use client";

import { useEffect, useState } from "react";
import {
  listSemesters,
  createSemester,
  Semester,
  SemesterCreateData,
} from "@/lib/api";

export default function SemestersPage() {
  const [semesters, setSemesters] = useState<Semester[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<SemesterCreateData>({
    name: "",
    academic_year_id: "",
    semester_type: "Fall",
    start_date: "",
    end_date: "",
    status: "Draft",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadSemesters();
  }, []);

  const loadSemesters = async () => {
    try {
      const res = await listSemesters(1, 50);
      setSemesters(res.data);
    } catch (err: any) {
      console.error("Failed to load semesters:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createSemester(formData);
      setSuccess("Semester created successfully!");
      setShowCreate(false);
      setFormData({
        name: "",
        academic_year_id: "",
        semester_type: "Fall",
        start_date: "",
        end_date: "",
        status: "Draft",
      });
      loadSemesters();
    } catch (err: any) {
      setError(err.message || "Failed to create semester");
    }
  };

  const handleChange = (key: keyof SemesterCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading semesters...</div>;

  return (
    <div className="admin-page semesters-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Semesters / Terms</h1>
          <p>Manage academic years and semesters/terms.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Add Semester
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Add New Semester</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Semester Name</label>
                <input
                  type="text"
                  name="name"
                  value={formData.name}
                  onChange={(e) => handleChange("name", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Academic Year ID</label>
                <input
                  type="text"
                  name="academic_year_id"
                  value={formData.academic_year_id}
                  onChange={(e) =>
                    handleChange("academic_year_id", e.target.value)
                  }
                  required
                />
              </div>
              <div className="form-group">
                <label>Semester Type</label>
                <select
                  name="semester_type"
                  value={formData.semester_type}
                  onChange={(e) =>
                    handleChange("semester_type", e.target.value)
                  }
                >
                  <option value="Fall">Fall</option>
                  <option value="Spring">Spring</option>
                  <option value="Summer">Summer</option>
                </select>
              </div>
              <div className="form-group">
                <label>Start Date</label>
                <input
                  type="date"
                  name="start_date"
                  value={formData.start_date}
                  onChange={(e) => handleChange("start_date", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>End Date</label>
                <input
                  type="date"
                  name="end_date"
                  value={formData.end_date}
                  onChange={(e) => handleChange("end_date", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Status</label>
                <select
                  name="status"
                  value={formData.status}
                  onChange={(e) => handleChange("status", e.target.value)}
                >
                  <option value="Draft">Draft</option>
                  <option value="Active">Active</option>
                  <option value="Completed">Completed</option>
                </select>
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Add Semester
              </button>
              <button
                type="button"
                className="btn btn-outline"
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
              <th>Academic Year</th>
              <th>Type</th>
              <th>Start Date</th>
              <th>End Date</th>
              <th>Status</th>
            </tr>
          </thead>
          <tbody>
            {semesters.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No semesters found.
                </td>
              </tr>
            ) : (
              semesters.map((sem) => (
                <tr key={sem.id}>
                  <td>{sem.name}</td>
                  <td>{sem.academic_year_id}</td>
                  <td>{sem.semester_type}</td>
                  <td>{new Date(sem.start_date).toLocaleDateString()}</td>
                  <td>{new Date(sem.end_date).toLocaleDateString()}</td>
                  <td>
                    <span
                      className={`status-badge ${sem.status.toLowerCase()}`}
                    >
                      {sem.status}
                    </span>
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
