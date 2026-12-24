"use client";

import { useEffect, useState } from "react";
import {
  listInstructors,
  createInstructor,
  Instructor,
  InstructorCreateData,
} from "@/lib/api";
import Link from "next/link";

export default function InstructorsPage() {
  const [instructors, setInstructors] = useState<Instructor[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<InstructorCreateData>({
    email: "",
    password: "",
    first_name: "",
    last_name: "",
    phone: "",
    employee_number: "",
    department_id: "",
    academic_title: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadInstructors();
  }, []);

  const loadInstructors = async () => {
    try {
      const res = await listInstructors(1, 50);
      setInstructors(res.data);
    } catch (err: any) {
      console.error("Failed to load instructors:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createInstructor(formData);
      setSuccess("Instructor created successfully!");
      setShowCreate(false);
      setFormData({
        email: "",
        password: "",
        first_name: "",
        last_name: "",
        phone: "",
        employee_number: "",
        department_id: "",
        academic_title: "",
      });
      loadInstructors();
    } catch (err: any) {
      setError(err.message || "Failed to create instructor");
    }
  };

  const handleChange = (key: keyof InstructorCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading instructors...</div>;

  return (
    <div className="admin-page instructors-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Instructor Management</h1>
          <p>
            Register and manage instructors, profiles, and course assignments.
          </p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Register Instructor
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Register New Instructor</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>First Name</label>
                <input
                  type="text"
                  name="first_name"
                  value={formData.first_name}
                  onChange={(e) => handleChange("first_name", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Last Name</label>
                <input
                  type="text"
                  name="last_name"
                  value={formData.last_name}
                  onChange={(e) => handleChange("last_name", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Email</label>
                <input
                  type="email"
                  name="email"
                  value={formData.email}
                  onChange={(e) => handleChange("email", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Password</label>
                <input
                  type="password"
                  name="password"
                  value={formData.password}
                  onChange={(e) => handleChange("password", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Phone</label>
                <input
                  type="tel"
                  name="phone"
                  value={formData.phone}
                  onChange={(e) => handleChange("phone", e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Employee Number</label>
                <input
                  type="text"
                  name="employee_number"
                  value={formData.employee_number}
                  onChange={(e) =>
                    handleChange("employee_number", e.target.value)
                  }
                  required
                />
              </div>
              <div className="form-group">
                <label>Department ID</label>
                <input
                  type="text"
                  name="department_id"
                  value={formData.department_id}
                  onChange={(e) =>
                    handleChange("department_id", e.target.value)
                  }
                />
              </div>
              <div className="form-group">
                <label>Academic Title</label>
                <input
                  type="text"
                  name="academic_title"
                  value={formData.academic_title}
                  onChange={(e) =>
                    handleChange("academic_title", e.target.value)
                  }
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Register Instructor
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
              <th>Employee #</th>
              <th>Name</th>
              <th>Email</th>
              <th>Title</th>
              <th>Department</th>
              <th>Status</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {instructors.length === 0 ? (
              <tr>
                <td colSpan={7} className="empty">
                  No instructors found.
                </td>
              </tr>
            ) : (
              instructors.map((instructor) => (
                <tr key={instructor.id}>
                  <td>
                    <span className="emp-number">
                      {instructor.employee_number}
                    </span>
                  </td>
                  <td>
                    <strong>
                      {instructor.first_name} {instructor.last_name}
                    </strong>
                    <br />
                    <span className="email">{instructor.email}</span>
                  </td>
                  <td>{instructor.email}</td>
                  <td>{instructor.academic_title || "N/A"}</td>
                  <td>{instructor.department_id || "N/A"}</td>
                  <td>
                    <span
                      className={`status-badge ${instructor.status.toLowerCase()}`}
                    >
                      {instructor.status}
                    </span>
                  </td>
                  <td>
                    <Link
                      href={`/admin/instructors/${instructor.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button
                      className={`btn btn-sm ${instructor.status === "Active" ? "btn-warning" : "btn-success"}`}
                    >
                      {instructor.status === "Active" ? "Suspend" : "Activate"}
                    </button>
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
