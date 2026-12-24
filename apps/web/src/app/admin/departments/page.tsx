"use client";

import { useEffect, useState } from "react";
import {
  listDepartments,
  createDepartment,
  Department,
  DepartmentCreateData,
} from "@/lib/api";
import Link from "next/link";

export default function DepartmentsPage() {
  const [departments, setDepartments] = useState<Department[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<DepartmentCreateData>({
    name: "",
    code: "",
    head_id: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadDepartments();
  }, []);

  const loadDepartments = async () => {
    try {
      const res = await listDepartments(1, 50);
      setDepartments(res.data);
    } catch (err: any) {
      console.error("Failed to load departments:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createDepartment(formData);
      setSuccess("Department created successfully!");
      setShowCreate(false);
      setFormData({ name: "", code: "", head_id: "" });
      loadDepartments();
    } catch (err: any) {
      setError(err.message || "Failed to create department");
    }
  };

  const handleChange = (key: keyof DepartmentCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading departments...</div>;

  return (
    <div className="admin-page departments-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Departments</h1>
          <p>Manage departments and academic units.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Add Department
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Add New Department</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Department Name</label>
                <input
                  type="text"
                  name="name"
                  value={formData.name}
                  onChange={(e) => handleChange("name", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Department Code</label>
                <input
                  type="text"
                  name="code"
                  value={formData.code}
                  onChange={(e) => handleChange("code", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Head of Department ID</label>
                <input
                  type="text"
                  name="head_id"
                  value={formData.head_id}
                  onChange={(e) => handleChange("head_id", e.target.value)}
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Add Department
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
              <th>Code</th>
              <th>Name</th>
              <th>Head ID</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {departments.length === 0 ? (
              <tr>
                <td colSpan={4} className="empty">
                  No departments found.
                </td>
              </tr>
            ) : (
              departments.map((dept) => (
                <tr key={dept.id}>
                  <td>
                    <span className="dept-code">{dept.code}</span>
                  </td>
                  <td>{dept.name}</td>
                  <td>{dept.head_id || "N/A"}</td>
                  <td>
                    <Link
                      href={`/admin/departments/${dept.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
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
