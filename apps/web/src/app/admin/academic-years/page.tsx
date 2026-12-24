"use client";

import { useEffect, useState } from "react";
import {
  listAcademicYears,
  createAcademicYear,
  AcademicYear,
  AcademicYearCreateData,
} from "@/lib/api";

export default function AcademicYearsPage() {
  const [years, setYears] = useState<AcademicYear[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<AcademicYearCreateData>({
    name: "",
    start_date: "",
    end_date: "",
    status: "Draft",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadAcademicYears();
  }, []);

  const loadAcademicYears = async () => {
    try {
      const res = await listAcademicYears(1, 50);
      setYears(res.data);
    } catch (err: any) {
      console.error("Failed to load academic years:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createAcademicYear(formData);
      setSuccess("Academic year created successfully!");
      setShowCreate(false);
      setFormData({ name: "", start_date: "", end_date: "", status: "Draft" });
      loadAcademicYears();
    } catch (err: any) {
      setError(err.message || "Failed to create academic year");
    }
  };

  const handleChange = (key: keyof AcademicYearCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading academic years...</div>;

  return (
    <div className="admin-page academic-years-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Academic Years</h1>
          <p>Manage academic years and semesters/terms.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Add Academic Year
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Add New Academic Year</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Academic Year Name</label>
                <input
                  type="text"
                  name="name"
                  value={formData.name}
                  onChange={(e) => handleChange("name", e.target.value)}
                  required
                />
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
                  <option value="Archived">Archived</option>
                </select>
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Add Academic Year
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
              <th>Start Date</th>
              <th>End Date</th>
              <th>Status</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {years.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No academic years found.
                </td>
              </tr>
            ) : (
              years.map((year) => (
                <tr key={year.id}>
                  <td>{year.name}</td>
                  <td>{new Date(year.start_date).toLocaleDateString()}</td>
                  <td>{new Date(year.end_date).toLocaleDateString()}</td>
                  <td>
                    <span
                      className={`status-badge ${year.status.toLowerCase()}`}
                    >
                      {year.status}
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
