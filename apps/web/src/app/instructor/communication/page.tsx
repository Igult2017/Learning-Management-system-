"use client";

import { useEffect, useState } from "react";
import {
  listInstructorCourses,
  listCourseStudents,
  listAllInstructorStudents,
  sendInstructorCommunication,
  listInstructorCommunicationHistory,
  listInstructorCommunicationTemplates,
  createInstructorCommunicationTemplate,
  InstructorCourse,
  InstructorStudent,
  InstructorCommunication,
  SendInstructorCommunicationData,
  InstructorCommunicationTemplate,
  InstructorCommunicationTemplateCreateData,
} from "@/lib/api";

export default function InstructorCommunicationPage() {
  const [courses, setCourses] = useState<InstructorCourse[]>([]);
  const [students, setStudents] = useState<InstructorStudent[]>([]);
  const [history, setHistory] = useState<InstructorCommunication[]>([]);
  const [templates, setTemplates] = useState<InstructorCommunicationTemplate[]>([]);
  const [loading, setLoading] = useState(true);
  const [showSend, setShowSend] = useState(false);
  const [showTemplate, setShowTemplate] = useState(false);
  const [selectedCourse, setSelectedCourse] = useState<string>("");
  const [recipientType, setRecipientType] = useState<"course_students" | "all_students" | "specific_students">("course_students");
  const [selectedStudents, setSelectedStudents] = useState<string[]>([]);
  const [formData, setFormData] = useState({
    subject: "",
    message: "",
    channel: "email" as "email" | "sms" | "whatsapp",
  });
  const [templateFormData, setTemplateFormData] = useState({
    name: "",
    subject: "",
    body: "",
    channel: "email" as "email" | "sms" | "whatsapp",
  });
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [sending, setSending] = useState(false);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    try {
      const [coursesRes, historyRes, templatesRes] = await Promise.all([
        listInstructorCourses(1, 50),
        listInstructorCommunicationHistory(1, 20),
        listInstructorCommunicationTemplates(1, 20),
      ]);
      setCourses(coursesRes.data);
      setHistory(historyRes.data);
      setTemplates(templatesRes.data);
    } catch (err: any) {
      console.error("Failed to load data:", err);
    } finally {
      setLoading(false);
    }
  };

  const loadStudents = async () => {
    if (recipientType === "course_students" && selectedCourse) {
      try {
        const res = await listCourseStudents(selectedCourse, 1, 200);
        setStudents(res.data);
      } catch (err: any) {
        console.error("Failed to load students:", err);
      }
    } else if (recipientType === "all_students") {
      try {
        const res = await listAllInstructorStudents(1, 200);
        setStudents(res.data);
      } catch (err: any) {
        console.error("Failed to load students:", err);
      }
    } else {
      setStudents([]);
    }
  };

  useEffect(() => {
    loadStudents();
  }, [recipientType, selectedCourse]);

  const handleRecipientTypeChange = (type: "course_students" | "all_students" | "specific_students") => {
    setRecipientType(type);
    if (type !== "course_students") {
      setSelectedCourse("");
    }
    setSelectedStudents([]);
  };

  const handleStudentSelect = (studentId: string, checked: boolean) => {
    if (checked) {
      setSelectedStudents([...selectedStudents, studentId]);
    } else {
      setSelectedStudents(selectedStudents.filter((id) => id !== studentId));
    }
  };

  const handleSelectAll = (checked: boolean) => {
    if (checked) {
      setSelectedStudents(students.map((s) => s.id));
    } else {
      setSelectedStudents([]);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!formData.subject.trim() || !formData.message.trim()) {
      setError("Subject and message are required");
      return;
    }

    let recipientIds: string[] | undefined;
    if (recipientType === "specific_students") {
      if (selectedStudents.length === 0) {
        setError("Please select at least one student");
        return;
      }
      recipientIds = selectedStudents;
    }

    setSending(true);
    setError(null);

    try {
      const data: SendInstructorCommunicationData = {
        course_id: recipientType === "course_students" ? selectedCourse : undefined,
        recipient_type: recipientType,
        recipient_ids: recipientIds,
        subject: formData.subject,
        message: formData.message,
        channel: formData.channel,
      };

      await sendInstructorCommunication(data);
      setSuccess("Message sent successfully!");
      setShowSend(false);
      setFormData({ subject: "", message: "", channel: "email" });
      setSelectedStudents([]);
      loadData();
    } catch (err: any) {
      setError(err.message || "Failed to send message");
    } finally {
      setSending(false);
    }
  };

  const handleTemplateSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!templateFormData.name.trim() || !templateFormData.subject.trim() || !templateFormData.body.trim()) {
      setError("All template fields are required");
      return;
    }

    try {
      const data: InstructorCommunicationTemplateCreateData = {
        name: templateFormData.name,
        subject: templateFormData.subject,
        body: templateFormData.body,
        channel: templateFormData.channel,
      };

      await createInstructorCommunicationTemplate(data);
      setSuccess("Template created successfully!");
      setShowTemplate(false);
      setTemplateFormData({ name: "", subject: "", body: "", channel: "email" });
      loadData();
    } catch (err: any) {
      setError(err.message || "Failed to create template");
    }
  };

  const useTemplate = (template: InstructorCommunicationTemplate) => {
    setFormData({
      subject: template.subject,
      message: template.body,
      channel: template.channel,
    });
    setShowSend(true);
  };

  const handleChange = (key: string, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleTemplateChange = (key: string, value: string) => {
    setTemplateFormData({ ...templateFormData, [key]: value });
  };

  if (loading) {
    return (
      <div className="instructor-communication-page">
        <div className="page-header">
          <h1>Bulk Communication</h1>
          <p>Send emails, SMS, and WhatsApp messages to your students.</p>
        </div>
        <div className="loading">Loading...</div>
      </div>
    );
  }

  const totalStudents = students.length;
  const hasRecipients = recipientType !== "specific_students" || selectedStudents.length > 0;

  return (
    <div className="instructor-communication-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Bulk Communication</h1>
          <p>Send emails, SMS, and WhatsApp messages to your students.</p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => setShowSend(true)}>
            <span>📤</span> Send Message
          </button>
          <button className="btn btn-secondary" onClick={() => setShowTemplate(true)}>
            <span>📋</span> Create Template
          </button>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      {/* Send Message Modal */}
      {showSend && (
        <div className="modal-overlay" onClick={() => setShowSend(false)}>
          <div className="modal-card" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h2>Send Message</h2>
              <button className="modal-close" onClick={() => setShowSend(false)}>×</button>
            </div>
            <form onSubmit={handleSubmit} className="create-form">
              <div className="form-grid">
                <div className="form-group">
                  <label>Recipient Type</label>
                  <div className="radio-group">
                    <label className="radio-label">
                      <input
                        type="radio"
                        name="recipient_type"
                        value="course_students"
                        checked={recipientType === "course_students"}
                        onChange={() => handleRecipientTypeChange("course_students")}
                      />
                      <span>Students in Selected Course</span>
                    </label>
                    <label className="radio-label">
                      <input
                        type="radio"
                        name="recipient_type"
                        value="all_students"
                        checked={recipientType === "all_students"}
                        onChange={() => handleRecipientTypeChange("all_students")}
                      />
                      <span>All My Students</span>
                    </label>
                    <label className="radio-label">
                      <input
                        type="radio"
                        name="recipient_type"
                        value="specific_students"
                        checked={recipientType === "specific_students"}
                        onChange={() => handleRecipientTypeChange("specific_students")}
                      />
                      <span>Select Specific Students</span>
                    </label>
                  </div>
                </div>

                {recipientType === "course_students" && (
                  <div className="form-group">
                    <label>Select Course</label>
                    <select
                      name="selected_course"
                      value={selectedCourse}
                      onChange={(e) => setSelectedCourse(e.target.value)}
                      required
                    >
                      <option value="">Choose a course...</option>
                      {courses.map((course) => (
                        <option key={course.id} value={course.id}>
                          {course.title} ({course.code}) - {course.studentCount} students
                        </option>
                      ))}
                    </select>
                  </div>
                )}

                {(recipientType === "course_students" || recipientType === "all_students") && students.length > 0 && (
                  <div className="form-group">
                    <label>Recipients ({totalStudents} students)</label>
                    <div className="student-list">
                      {recipientType !== "specific_students" && (
                        <label className="checkbox-label">
                          <input
                            type="checkbox"
                            onChange={(e) => handleSelectAll(e.target.checked)}
                          />
                          <span>Select All</span>
                        </label>
                      )}
                      {students.slice(0, 20).map((student) => (
                        <label key={student.id} className="checkbox-label">
                          <input
                            type="checkbox"
                            checked={selectedStudents.includes(student.id)}
                            onChange={(e) => handleStudentSelect(student.id, e.target.checked)}
                            disabled={recipientType !== "specific_students"}
                          />
                          <span>
                            {student.first_name} {student.last_name} ({student.email})
                            {student.course_name && ` - ${student.course_name}`}
                          </span>
                        </label>
                      ))}
                      {students.length > 20 && (
                        <p className="text-sm text-gray-500">
                          Showing first 20 of {students.length} students
                        </p>
                      )}
                    </div>
                  </div>
                )}

                <div className="form-group">
                  <label>Channel</label>
                  <select
                    name="channel"
                    value={formData.channel}
                    onChange={(e) => handleChange("channel", e.target.value as any)}
                  >
                    <option value="email">📧 Email</option>
                    <option value="sms">📱 SMS</option>
                    <option value="whatsapp">💬 WhatsApp</option>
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
                    placeholder="Enter message subject"
                  />
                </div>

                <div className="form-group">
                  <label>Message</label>
                  <textarea
                    name="message"
                    value={formData.message}
                    onChange={(e) => handleChange("message", e.target.value)}
                    rows={6}
                    required
                    placeholder="Enter your message..."
                  />
                </div>
              </div>
              <div className="form-actions">
                <button type="submit" className="btn btn-primary" disabled={sending || !hasRecipients}>
                  {sending ? "Sending..." : "Send Message"}
                </button>
                <button type="button" className="btn btn-outline" onClick={() => setShowSend(false)}>
                  Cancel
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Create Template Modal */}
      {showTemplate && (
        <div className="modal-overlay" onClick={() => setShowTemplate(false)}>
          <div className="modal-card" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h2>Create Template</h2>
              <button className="modal-close" onClick={() => setShowTemplate(false)}>×</button>
            </div>
            <form onSubmit={handleTemplateSubmit} className="create-form">
              <div className="form-grid">
                <div className="form-group">
                  <label>Template Name</label>
                  <input
                    type="text"
                    name="name"
                    value={templateFormData.name}
                    onChange={(e) => handleTemplateChange("name", e.target.value)}
                    required
                    placeholder="e.g., Assignment Reminder, Exam Notification"
                  />
                </div>
                <div className="form-group">
                  <label>Channel</label>
                  <select
                    name="channel"
                    value={templateFormData.channel}
                    onChange={(e) => handleTemplateChange("channel", e.target.value as any)}
                  >
                    <option value="email">📧 Email</option>
                    <option value="sms">📱 SMS</option>
                    <option value="whatsapp">💬 WhatsApp</option>
                  </select>
                </div>
                <div className="form-group">
                  <label>Subject</label>
                  <input
                    type="text"
                    name="subject"
                    value={templateFormData.subject}
                    onChange={(e) => handleTemplateChange("subject", e.target.value)}
                    required
                    placeholder="Template subject"
                  />
                </div>
                <div className="form-group">
                  <label>Message Body</label>
                  <textarea
                    name="body"
                    value={templateFormData.body}
                    onChange={(e) => handleTemplateChange("body", e.target.value)}
                    rows={6}
                    required
                    placeholder="Template message body. Use {{student_name}}, {{course_name}} for personalization."
                  />
                </div>
              </div>
              <div className="form-actions">
                <button type="submit" className="btn btn-primary">Create Template</button>
                <button type="button" className="btn btn-outline" onClick={() => setShowTemplate(false)}>
                  Cancel
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Templates Section */}
      {templates.length > 0 && (
        <section className="templates-section">
          <div className="section-header">
            <h2>Message Templates</h2>
          </div>
          <div className="templates-grid">
            {templates.map((template) => (
              <div key={template.id} className="template-card">
                <div className="template-header">
                  <h3>{template.name}</h3>
                  <span className={`channel-badge ${template.channel}`}>{template.channel}</span>
                </div>
                <p className="template-subject">{template.subject}</p>
                <p className="template-preview">{template.body.substring(0, 100)}...</p>
                <div className="template-actions">
                  <button
                    className="btn btn-sm btn-primary"
                    onClick={() => useTemplate(template)}
                  >
                    Use Template
                  </button>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      {/* Communication History Section */}
      <section className="history-section">
        <div className="section-header">
          <h2>Communication History</h2>
        </div>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Date</th>
                <th>Recipients</th>
                <th>Subject</th>
                <th>Channel</th>
                <th>Status</th>
                <th>Sent Count</th>
              </tr>
            </thead>
            <tbody>
              {history.length === 0 ? (
                <tr>
                  <td colSpan={6} className="empty">
                    No communication history found.
                  </td>
                </tr>
              ) : (
                history.map((msg) => (
                  <tr key={msg.id}>
                    <td>{new Date(msg.sent_at).toLocaleDateString()}</td>
                    <td>{msg.recipient_type.replace("_", " ")}</td>
                    <td>{msg.subject}</td>
                    <td>
                      <span className={`channel-badge ${msg.channel}`}>{msg.channel}</span>
                    </td>
                    <td>
                      <span className={`status-badge ${msg.status.toLowerCase()}`}>{msg.status}</span>
                    </td>
                    <td>{msg.sent_count}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}