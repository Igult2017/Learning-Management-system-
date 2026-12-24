"use client";

import { useEffect, useState } from "react";
import { listParents, createParent, Parent, ParentCreateData } from "@/lib/api";
import Link from "next/link";

export default function ParentsPage() {
  const [parents, setParents] = useState<Parent[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<ParentCreateData>({
    email: "",
    password: "",
    first_name: "",
    last_name: "",
    phone: "",
    linked_children: "",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadParents();
  }, []);

  const loadParents = async () => {
    try {
      const res = await listParents(1, 50);
      setParents(res.data);
    } catch (err: any) {
      console.error("Failed to load parents:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createParent(formData);
      setSuccess("Parent created successfully!");
      setShowCreate(false);
      setFormData({
        email: "",
        password: "",
        first_name: "",
        last_name: "",
        phone: "",
        linked_children: "",
      });
      loadParents();
    } catch (err: any) {
      setError(err.message || "Failed to create parent");
    }
  };

  const handleChange = (key: keyof ParentCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading parents...</div>;

  return (
    <div className="admin-page parents-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Parent Management</h1>
          <p>Register and manage parent accounts and link to children.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Register Parent
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Register New Parent</h2>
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
                <label>Linked Children (comma-separated)</label>
                <input
                  type="text"
                  name="linked_children"
                  value={formData.linked_children}
                  onChange={(e) =>
                    handleChange("linked_children", e.target.value)
                  }
                  placeholder="e.g. STU001, STU002"
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Register Parent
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
              <th>Email</th>
              <th>Phone</th>
              <th>Status</th>
              <th>Linked Children</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {parents.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No parents found.
                </td>
              </tr>
            ) : (
              parents.map((parent) => (
                <tr key={parent.id}>
                  <td>
                    <strong>
                      {parent.first_name} {parent.last_name}
                    </strong>
                  </td>
                  <td>{parent.email}</td>
                  <td>{parent.phone || "N/A"}</td>
                  <td>
                    <span
                      className={`status-badge ${parent.status.toLowerCase()}`}
                    >
                      {parent.status}
                    </span>
                  </td>
                  <td>{parent.linked_children?.length || 0}</td>
                  <td>
                    <Link
                      href={`/admin/parents/${parent.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button
                      className={`btn btn-sm ${parent.status === "Active" ? "btn-warning" : "btn-success"}`}
                    >
                      {parent.status === "Active" ? "Suspend" : "Activate"}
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
