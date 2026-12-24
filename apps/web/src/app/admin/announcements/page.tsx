"use client";

import { useEffect, useState } from "react";
import {
  listAnnouncements,
  createAnnouncement,
  Announcement,
  AnnouncementCreateData,
} from "@/lib/api";

export default function AnnouncementsPage() {
  const [announcements, setAnnouncements] = useState<Announcement[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<AnnouncementCreateData>({
    course_id: "",
    title: "",
    content: "",
    is_published: false,
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadAnnouncements();
  }, []);

  const loadAnnouncements = async () => {
    try {
      const res = await listAnnouncements(1, 50);
      setAnnouncements(res.data);
    } catch (err: any) {
      console.error("Failed to load announcements:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createAnnouncement({
        course_id: formData.course_id || undefined,
        title: formData.title,
        content: formData.content,
        is_published: formData.is_published,
      });
      setSuccess("Announcement created successfully!");
      setShowCreate(false);
      setFormData({
        course_id: "",
        title: "",
        content: "",
        is_published: false,
      });
      loadAnnouncements();
    } catch (err: any) {
      setError(err.message || "Failed to create announcement");
    }
  };

  const handleChange = (
    key: keyof AnnouncementCreateData,
    value: string | boolean,
  ) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) return <div className="loading">Loading announcements...</div>;

  return (
    <div className="admin-page announcements-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Announcements</h1>
          <p>Create and publish institutional announcements.</p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>📢</span> Create Announcement
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create New Announcement</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Course ID (optional)</label>
                <input
                  type="text"
                  name="course_id"
                  value={formData.course_id}
                  onChange={(e) => handleChange("course_id", e.target.value)}
                  placeholder="Leave blank for institutional announcement"
                />
              </div>
              <div className="form-group">
                <label>Title</label>
                <input
                  type="text"
                  name="title"
                  value={formData.title}
                  onChange={(e) => handleChange("title", e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Content</label>
                <textarea
                  name="content"
                  value={formData.content}
                  onChange={(e) => handleChange("content", e.target.value)}
                  rows={5}
                  required
                />
              </div>
              <div className="form-group">
                <label>Publish Immediately</label>
                <input
                  type="checkbox"
                  name="is_published"
                  checked={formData.is_published}
                  onChange={(e) =>
                    handleChange("is_published", e.target.checked)
                  }
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Publish Announcement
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
              <th>Title</th>
              <th>Course ID</th>
              <th>Published</th>
              <th>Created At</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {announcements.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No announcements found.
                </td>
              </tr>
            ) : (
              announcements.map((ann) => (
                <tr key={ann.id}>
                  <td>{ann.title}</td>
                  <td>{ann.course_id || "Institutional"}</td>
                  <td>
                    <span
                      className={`status-badge ${ann.is_published ? "published" : "draft"}`}
                    >
                      {ann.is_published ? "Published" : "Draft"}
                    </span>
                  </td>
                  <td>{new Date(ann.created_at).toLocaleDateString()}</td>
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
