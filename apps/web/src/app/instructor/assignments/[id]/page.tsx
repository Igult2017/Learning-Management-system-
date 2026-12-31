"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  getInstructorAssignment,
  listInstructorAssignmentSubmissions,
  getNonSubmitters,
  contactNonSubmitters,
  listInstructorAssignmentDiscussions,
  InstructorAssignmentDetails,
  InstructorAssignmentSubmission,
  NonSubmitter,
  InstructorAssignmentDiscussion,
} from "@/lib/api";

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    draft: "badge-secondary",
    submitted: "badge-info",
    graded: "badge-success",
    pending: "badge-warning",
    late: "badge-error",
  };
  return (
    <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
      {status}
    </span>
  );
};

const ChannelBadge = ({ channel }: { channel: string }) => {
  const icons: Record<string, string> = {
    email: "📧",
    sms: "📱",
    whatsapp: "💬",
  };
  return (
    <span className="channel-badge">
      {icons[channel] || ""} {channel}
    </span>
  );
};

export default function InstructorAssignmentDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const [assignment, setAssignment] = useState<InstructorAssignmentDetails | null>(null);
  const [submissions, setSubmissions] = useState<InstructorAssignmentSubmission[]>([]);
  const [nonSubmitters, setNonSubmitters] = useState<NonSubmitter[]>([]);
  const [discussions, setDiscussions] = useState<InstructorAssignmentDiscussion[]>([]);
  const [loading, setLoading] = useState(true);
  const [activeTab, setActiveTab] = useState<"submissions" | "non-submitters" | "details" | "discussions">("submissions");
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [contactLoading, setContactLoading] = useState(false);
  const [contactForm, setContactForm] = useState({
    subject: "",
    message: "",
    channel: "email" as "email" | "sms" | "whatsapp",
  });

  const { id } = await params;

  useEffect(() => {
    loadData();
  }, [id]);

  const loadData = async () => {
    try {
      const [assignmentRes, submissionsRes, nonSubmittersRes, discussionsRes] = await Promise.all([
        getInstructorAssignment(id),
        listInstructorAssignmentSubmissions(id, 1, 100),
        getNonSubmitters(id),
        listInstructorAssignmentDiscussions(id),
      ]);
      setAssignment(assignmentRes.data);
      setSubmissions(submissionsRes.data);
      setNonSubmitters(nonSubmittersRes.data);
      setDiscussions(discussionsRes.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || "Failed to load assignment");
    } finally {
      setLoading(false);
    }
  };

  const handleContactNonSubmitters = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!contactForm.subject.trim() || !contactForm.message.trim()) {
      setError("Subject and message are required");
      return;
    }
    setContactLoading(true);
    setError(null);
    try {
      await contactNonSubmitters(id, contactForm);
      setSuccess(`Message sent to ${nonSubmitters.length} students via ${contactForm.channel}`);
      setContactForm({ subject: "", message: "", channel: "email" });
    } catch (err: any) {
      setError(err.message || "Failed to send message");
    } finally {
      setContactLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Assignment Details</h1>
        </div>
        <div className="loading">Loading...</div>
      </div>
    );
  }

  if (error && !assignment) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Assignment Details</h1>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  if (!assignment) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Assignment Not Found</h1>
        </div>
        <div className="empty-state">
          <p>Assignment not found.</p>
          <Link href="/instructor/assignments" className="btn btn-primary">Back to Assignments</Link>
        </div>
      </div>
    );
  }

  const isLate = assignment.late_deadline && new Date(assignment.late_deadline) < new Date();
  const isPastDue = new Date(assignment.due_date) < new Date();

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>{assignment.title}</h1>
          <p>{assignment.course_name} ({assignment.course_id})</p>
        </div>
        <div className="header-actions">
          <Link href="/instructor/assignments" className="btn btn-secondary">
            ← Back to Assignments
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      <div className="tabs">
        <button
          className={`tab-btn ${activeTab === "details" ? "active" : ""}`}
          onClick={() => setActiveTab("details")}
        >
          Details
        </button>
        <button
          className={`tab-btn ${activeTab === "submissions" ? "active" : ""}`}
          onClick={() => setActiveTab("submissions")}
        >
          Submissions ({assignment.submission_count})
        </button>
        <button
          className={`tab-btn ${activeTab === "non-submitters" ? "active" : ""}`}
          onClick={() => setActiveTab("non-submitters")}
        >
          Non-Submitters ({nonSubmitters.length})
        </button>
        <button
          className={`tab-btn ${activeTab === "discussions" ? "active" : ""}`}
          onClick={() => setActiveTab("discussions")}
        >
          Discussions ({discussions.length})
        </button>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {/* Details Tab */}
      {activeTab === "details" && (
        <div className="tab-content">
          <div className="assignment-details">
            <div className="detail-grid">
              <div className="detail-card">
                <h3>Description</h3>
                <p>{assignment.description}</p>
              </div>
              {assignment.instructions && (
                <div className="detail-card">
                  <h3>Instructions</h3>
                  <p>{assignment.instructions}</p>
                </div>
              )}
              <div className="detail-card">
                <h3>Details</h3>
                <dl className="detail-list">
                  <dt>Max Score</dt>
                  <dd>{assignment.max_score} points</dd>
                  <dt>Weight</dt>
                  <dd>{assignment.weight}%</dd>
                  <dt>Due Date</dt>
                  <dd>
                    <span className={isPastDue ? "text-red-600" : ""}>
                      {new Date(assignment.due_date).toLocaleString()}
                    </span>
                  </dd>
                  {assignment.late_deadline && (
                    <>
                      <dt>Late Deadline</dt>
                      <dd className={isLate ? "text-red-600" : ""}>
                        {new Date(assignment.late_deadline!).toLocaleString()}
                      </dd>
                    </>
                  )}
                  <dt>Allowed File Types</dt>
                  <dd>{assignment.allowed_file_types.join(", ")}</dd>
                  <dt>Max File Size</dt>
                  <dd>{assignment.max_file_size_mb} MB</dd>
                  <dt>Max Attempts</dt>
                  <dd>{assignment.max_submission_attempts}</dd>
                  <dt>Allow Resubmission</dt>
                  <dd>{assignment.allow_resubmission ? "Yes" : "No"}</dd>
                  <dt>Status</dt>
                  <dd><StatusBadge status={assignment.status} /></dd>
                </dl>
              </div>
            </div>

            {assignment.attachments.length > 0 && (
              <div className="attachments-section">
                <h3>Attachments</h3>
                <ul className="attachments-list">
                  {assignment.attachments.map((att) => (
                    <li key={att.id}>
                      <a href={att.url} target="_blank" rel="noopener noreferrer">
                        {att.filename} ({att.size} KB)
                      </a>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        </div>
      )}

      {/* Submissions Tab */}
      {activeTab === "submissions" && (
        <div className="tab-content">
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Student</th>
                  <th>Email</th>
                  <th>Submitted</th>
                  <th>Status</th>
                  <th>Score</th>
                  <th>Feedback</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {submissions.length === 0 ? (
                  <tr>
                    <td colSpan={7} className="empty">No submissions yet.</td>
                  </tr>
                ) : (
                  submissions.map((sub) => (
                    <tr key={sub.id}>
                      <td>
                        <strong>{sub.student_name}</strong>
                        <span className="text-sm text-gray-500">{sub.student_registration}</span>
                      </td>
                      <td>{sub.student_email}</td>
                      <td>{sub.submitted_at ? new Date(sub.submitted_at).toLocaleString() : "Not submitted"}</td>
                      <td><StatusBadge status={sub.status} /></td>
                      <td>
                        {sub.score !== undefined ? `${sub.score} / ${sub.max_score}` : "Not graded"}
                      </td>
                      <td>{sub.feedback?.substring(0, 50) || "-"}</td>
                      <td className="actions">
                        <Link href={`/instructor/assignments/${id}/submissions/${sub.id}`} className="btn btn-sm btn-primary">
                          View
                        </Link>
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Non-Submitters Tab */}
      {activeTab === "non-submitters" && (
        <div className="tab-content">
          {nonSubmitters.length === 0 ? (
            <div className="empty-state success">
              <h3>All students have submitted!</h3>
              <p>Great job - every student has submitted this assignment.</p>
            </div>
          ) : (
            <>
              <div className="non-submitters-header">
                <h3>{nonSubmitters.length} students haven't submitted</h3>
                <p>These students have not yet submitted this assignment. You can send them a reminder.</p>
              </div>

              <div className="table-container">
                <table>
                  <thead>
                    <tr>
                      <th>Student</th>
                      <th>Email</th>
                      <th>Registration</th>
                      <th>Course</th>
                      <th>Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    {nonSubmitters.map((student) => (
                      <tr key={student.student_id}>
                        <td><strong>{student.student_name}</strong></td>
                        <td>{student.student_email}</td>
                        <td>{student.student_registration}</td>
                        <td>{student.course_name}</td>
                        <td>
                          <button
                            className="btn btn-sm btn-primary"
                            onClick={() => {
                              setContactForm({
                                subject: `Reminder: ${assignment.title} - Due Soon`,
                                message: `Hi ${student.student_name},\n\nThis is a reminder that the assignment "${assignment.title}" for ${assignment.course_name} is due on ${new Date(assignment.due_date).toLocaleDateString()}. Please submit your work as soon as possible.\n\nBest regards,\nYour Instructor`,
                                channel: "email",
                              });
                            }}
                          >
                            Contact
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              <div className="contact-form-section">
                <h3>Send Bulk Reminder to All Non-Submitters</h3>
                <form onSubmit={handleContactNonSubmitters} className="contact-form">
                  <div className="form-grid">
                    <div className="form-group">
                      <label>Channel</label>
                      <select
                        value={contactForm.channel}
                        onChange={(e) => setContactForm({ ...contactForm, channel: e.target.value as any })}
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
                        value={contactForm.subject}
                        onChange={(e) => setContactForm({ ...contactForm, subject: e.target.value })}
                        placeholder="Reminder: Assignment Due Soon"
                        required
                      />
                    </div>
                    <div className="form-group full-width">
                      <label>Message</label>
                      <textarea
                        value={contactForm.message}
                        onChange={(e) => setContactForm({ ...contactForm, message: e.target.value })}
                        rows={6}
                        placeholder="Your message to students..."
                        required
                      />
                    </div>
                  </div>
                  <div className="form-actions">
                    <button type="submit" className="btn btn-primary" disabled={contactLoading}>
                      {contactLoading ? "Sending..." : `Send to ${nonSubmitters.length} Students via ${contactForm.channel}`}
                    </button>
                    <button type="button" className="btn btn-secondary" onClick={() => setContactForm({ subject: "", message: "", channel: "email" })}>
                      Clear
                    </button>
                  </div>
                </form>
              </div>
            </>
          )}
        </div>
      )}
    </div>

      {/* Discussions Tab */}
      {activeTab === "discussions" && (
        <div className="tab-content">
          {discussions.length === 0 ? (
            <div className="empty-state">
              <h3>No discussions linked to this assignment</h3>
              <p>Create a discussion thread and link it to this assignment from the course discussions page.</p>
            </div>
          ) : (
            <div className="table-container">
              <table>
                <thead>
                  <tr>
                    <th>Thread</th>
                    <th>Course</th>
                    <th>Author</th>
                    <th>Replies</th>
                    <th>Created</th>
                    <th>Required</th>
                    <th>Actions</th>
                  </tr>
                </thead>
                <tbody>
                  {discussions.map((discussion) => (
                    <tr key={discussion.id}>
                      <td>
                        <strong>{discussion.thread_title}</strong>
                        <p className="text-sm text-gray-500">{discussion.thread_content.substring(0, 100)}...</p>
                      </td>
                      <td>{discussion.course_name}</td>
                      <td>{discussion.author_name} <span className="badge badge-lecturer">{discussion.author_role}</span></td>
                      <td>{discussion.reply_count}</td>
                      <td>{new Date(discussion.created_at).toLocaleDateString()}</td>
                      <td>{discussion.is_required ? <span className="badge badge-success">Yes</span> : <span className="badge badge-secondary">No</span>}</td>
                      <td className="actions">
                        <Link href={`/instructor/discussions/${discussion.thread_id}`} className="btn btn-sm btn-primary">
                          View
                        </Link>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}
    </div>
  );
}