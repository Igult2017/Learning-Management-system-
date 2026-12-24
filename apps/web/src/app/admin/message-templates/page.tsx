"use client";

import { useEffect, useState } from "react";
import {
  listMessageTemplates,
  createMessageTemplate,
  MessageTemplate,
  MessageTemplateCreateData,
} from "@/lib/api";

export default function MessageTemplatesPage() {
  const [templates, setTemplates] = useState<MessageTemplate[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<MessageTemplateCreateData>({
    name: "",
    subject: "",
    body: "",
    type: "email",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadTemplates();
  }, []);

  const loadTemplates = async () => {
    try {
      const res = await listMessageTemplates(1, 50);
      setTemplates(res.data);
    } catch (err: any) {
      console.error("Failed to load message templates:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createMessageTemplate(formData);
      setSuccess("Message template created successfully!");
      setShowCreate(false);
      setFormData({ name: "", subject: "", body: "", type: "email" });
      loadTemplates();
    } catch (err: any) {
      setError(err.message || "Failed to create message template");
    }
  };

  const handleChange = (
    key: keyof MessageTemplateCreateData,
    value: string,
  ) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading templates...</div>;

  return (
    <div className="admin-page message-templates-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Message Templates</h1>
          <p>Manage message templates for email, SMS, and WhatsApp.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Create Template
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create New Message Template</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Template Name</label>
                <input
                  type="text"
                  name="name"
                  value={formData.name}
                  onChange={(e) => handleChange("name", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Subject</label>
                <input
                  type="text"
                  name="subject"
                  value={formData.subject}
                  onChange={(e) => handleChange("subject", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Type</label>
                <select
                  name="type"
                  value={formData.type}
                  onChange={(e) => handleChange("type", e.target.value)}
                >
                  <option value="email">Email</option>
                  <option value="sms">SMS</option>
                  <option value="whatsapp">WhatsApp</option>
                </select>
              </div>
              <div className="form-group">
                <label>Body / Message</label>
                <textarea
                  name="body"
                  value={formData.body}
                  onChange={(e) => handleChange("body", e.target.value)}
                  rows={6}
                  required
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Create Template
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
              <th>Subject</th>
              <th>Type</th>
              <th>Created At</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {templates.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No message templates found.
                </td>
              </tr>
            ) : (
              templates.map((tmpl) => (
                <tr key={tmpl.id}>
                  <td>{tmpl.name}</td>
                  <td>{tmpl.subject}</td>
                  <td>
                    <span className={`status-badge ${tmpl.type}`}>
                      {tmpl.type}
                    </span>
                  </td>
                  <td>{new Date(tmpl.created_at).toLocaleDateString()}</td>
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
