"use client";

import { useEffect, useState } from "react";
import {
  listStudents,
  createStudent,
  Student,
  StudentCreateData,
} from "@/lib/api";
import Link from "next/link";

export default function StudentsPage() {
  const [students, setStudents] = useState<Student[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<StudentCreateData>({
    email: "",
    password: "",
    first_name: "",
    last_name: "",
    phone: "",
    registration_number: "",
    program_id: "",
    semester_id: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadStudents();
  }, []);

  const loadStudents = async () => {
    try {
      const res = await listStudents(1, 50);
      setStudents(res.data);
    } catch (err: any) {
      console.error("Failed to load students:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createStudent(formData);
      setSuccess("Student created successfully!");
      setShowCreate(false);
      setFormData({
        email: "",
        password: "",
        first_name: "",
        last_name: "",
        phone: "",
        registration_number: "",
        program_id: "",
        semester_id: "",
      });
      loadStudents();
    } catch (err: any) {
      setError(err.message || "Failed to create student");
    }
  };

  const handleChange = (key: keyof StudentCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading students...</div>;

  return (
    <div className="admin-page students-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Student Management</h1>
          <p>Register and manage students, profiles, and admission records.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Register Student
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Register New Student</h2>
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
                <label>Registration Number</label>
                <input
                  type="text"
                  name="registration_number"
                  value={formData.registration_number}
                  onChange={(e) =>
                    handleChange("registration_number", e.target.value)
                  }
                  required
                />
              </div>
              <div className="form-group">
                <label>Program ID</label>
                <input
                  type="text"
                  name="program_id"
                  value={formData.program_id}
                  onChange={(e) => handleChange("program_id", e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Semester ID</label>
                <input
                  type="text"
                  name="semester_id"
                  value={formData.semester_id}
                  onChange={(e) => handleChange("semester_id", e.target.value)}
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Register Student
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
              <th>Registration #</th>
              <th>Name</th>
              <th>Email</th>
              <th>Status</th>
              <th>Program</th>
              <th>Semester</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {students.length === 0 ? (
              <tr>
                <td colSpan={7} className="empty">
                  No students found.
                </td>
              </tr>
            ) : (
              students.map((student) => (
                <tr key={student.id}>
                  <td>
                    <span className="reg-number">
                      {student.registration_number}
                    </span>
                  </td>
                  <td>
                    <strong>
                      {student.first_name} {student.last_name}
                    </strong>
                    <br />
                    <span className="email">{student.email}</span>
                  </td>
                  <td>{student.email}</td>
                  <td>
                    <span
                      className={`status-badge ${student.status.toLowerCase()}`}
                    >
                      {student.status}
                    </span>
                  </td>
                  <td>{student.program_id || "N/A"}</td>
                  <td>{student.semester_id || "N/A"}</td>
                  <td>
                    <Link
                      href={`/admin/students/${student.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button
                      className={`btn btn-sm ${student.status === "Active" ? "btn-warning" : "btn-success"}`}
                    >
                      {student.status === "Active" ? "Suspend" : "Activate"}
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
