"use client";

import { useEffect, useState } from "react";
import {
  listCommunicationHistory,
  sendCommunication,
  CommunicationHistory,
} from "@/lib/api";

export default function CommunicationHistoryPage() {
  const [history, setHistory] = useState<CommunicationHistory[]>([]);
  const [loading, setLoading] = useState(true);
  const [showSend, setShowSend] = useState(false);
  const [formData, setFormData] = useState({
    recipient_type: "all",
    recipient_id: "",
    subject: "",
    message: "",
    channel: "email" as "email" | "sms" | "whatsapp",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadHistory();
  }, []);

  const loadHistory = async () => {
    try {
      const res = await listCommunicationHistory(1, 50);
      setHistory(res.data);
    } catch (err: any) {
      console.error("Failed to load communication history:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await sendCommunication(formData);
      setSuccess("Message sent successfully!");
      setShowSend(false);
      setFormData({
        recipient_type: "all",
        recipient_id: "",
        subject: "",
        message: "",
        channel: "email",
      });
      loadHistory();
    } catch (err: any) {
      setError(err.message || "Failed to send message");
    }
  };

  const handleChange = (key: string, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading)
    return <div className="loading">Loading communication history...</div>;

  return (
    <div className="admin-page communication-history-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Communication History</h1>
          <p>
            Send emails, SMS, and WhatsApp messages to students, instructors,
            and parents.
          </p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => setShowSend(true)}>
            <span>📤</span> Send Message
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {showSend && (
        <div className="create-card">
          <h2>Send Message</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Recipient Type</label>
                <select
                  name="recipient_type"
                  value={formData.recipient_type}
                  onChange={(e) =>
                    handleChange("recipient_type", e.target.value)
                  }
                >
                  <option value="all">All Users</option>
                  <option value="students">Students</option>
                  <option value="instructors">Instructors</option>
                  <option value="parents">Parents</option>
                  <option value="specific">Specific User</option>
                </select>
              </div>
              <div className="form-group">
                <label>Recipient ID (if specific user)</label>
                <input
                  type="text"
                  name="recipient_id"
                  value={formData.recipient_id}
                  onChange={(e) => handleChange("recipient_id", e.target.value)}
                />
              </div>
              <div className="form-group">
                <label>Channel</label>
                <select
                  name="channel"
                  value={formData.channel}
                  onChange={(e) =>
                    handleChange("channel", e.target.value as any)
                  }
                >
                  <option value="email">Email</option>
                  <option value="sms">SMS</option>
                  <option value="whatsapp">WhatsApp</option>
                </select>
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
                <label>Message</label>
                <textarea
                  name="message"
                  value={formData.message}
                  onChange={(e) => handleChange("message", e.target.value)}
                  rows={5}
                  required
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary">
                Send Message
              </button>
              <button
                type="button"
                className="btn btn-outline"
                onClick={() => setShowSend(false)}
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
              <th>Recipient Type</th>
              <th>Subject</th>
              <th>Channel</th>
              <th>Status</th>
              <th>Sent At</th>
            </tr>
          </thead>
          <tbody>
            {history.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No communication history found.
                </td>
              </tr>
            ) : (
              history.map((msg) => (
                <tr key={msg.id}>
                  <td>{msg.recipient_type}</td>
                  <td>{msg.subject}</td>
                  <td>{msg.channel}</td>
                  <td>
                    <span
                      className={`status-badge ${msg.status.toLowerCase()}`}
                    >
                      {msg.status}
                    </span>
                  </td>
                  <td>{new Date(msg.sent_at).toLocaleDateString()}</td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
