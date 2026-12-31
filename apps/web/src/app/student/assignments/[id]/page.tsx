'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { getStudentCourse, submitAssignment, StudentAssignment, StudentAssignmentSubmission } from "@/lib/api";

interface Assignment {
  id: string;
  title: string;
  description: string;
  courseId: string;
  courseName: string;
  courseCode: string;
  lecturerName: string;
  dueDate: string;
  lateDeadline?: string;
  maxScore: number;
  weight: number;
  status: 'pending' | 'submitted' | 'graded' | 'late';
  submittedAt?: string;
  gradedAt?: string;
  score?: number;
  feedback?: string;
  fileUrl?: string;
  allowedFileTypes: string[];
  maxFileSizeMb: number;
  maxSubmissionAttempts: number;
  allowResubmission: boolean;
  instructions?: string;
  attachments: Array<{ id: string; filename: string; url: string; size: number }>;
}

interface StudentAssignmentSubmission {
  id: string;
  assignment_id: string;
  student_id: string;
  student_name: string;
  student_email: string;
  student_registration: string;
  submission_text?: string;
  file_url?: string;
  status: string;
  submitted_at?: string;
  graded_at?: string;
  score?: number;
  max_score: number;
  feedback?: string;
}

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    pending: "badge-secondary",
    submitted: "badge-info",
    graded: "badge-success",
    late: "badge-warning",
  };
  return (
    <span className={`status-badge ${colors[status?.toLowerCase()] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function AssignmentPage() {
  const params = await useParams();
  const router = useRouter();
  const assignmentId = params.id as string;

  const [assignment, setAssignment] = useState<Assignment | null>(null);
  const [file, setFile] = useState<File | null>(null);
  const [submissionText, setSubmissionText] = useState('');
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [success, setSuccess] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    loadAssignment();
  }, [assignmentId]);

  const loadAssignment = async () => {
    try {
      const res = await getStudentCourse(assignmentId);
      if (res.data) {
        setAssignment(res.data as unknown as Assignment);
      } else {
        throw new Error("Assignment not found");
      }
    } catch (err: any) {
      setError(err.message || "Failed to load assignment");
    } finally {
      setLoading(false);
    }
  };

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files[0]) {
      const file = e.target.files[0];
      // Validate file type
      const allowedTypes = ['.pdf', '.doc', '.docx', '.html', '.css', '.js', '.txt', '.zip'];
      const fileExt = '.' + file.name.split('.').pop()?.toLowerCase();
      if (!allowedTypes.includes(fileExt)) {
        setError('File type not allowed. Allowed: ' + allowedTypes.join(', '));
        return;
      }
      // Validate file size (10MB max)
      if (file.size > 10 * 1024 * 1024) {
        setError('File size exceeds 10MB limit');
        return;
      }
      setFile(file);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!file && !submissionText.trim()) {
      setError('Please provide a file or submission text');
      return;
    }
    setSubmitting(true);
    setError('');

    try {
      await submitAssignment(assignmentId, {
        submissionText: submissionText || undefined,
        fileUrl: file ? URL.createObjectURL(file) : undefined,
      });
      setSuccess(true);
      setSubmitting(false);
      // Reload assignment to update status
      loadAssignment();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to submit assignment');
      setSubmitting(false);
    }
  };

  const isPastDue = assignment && new Date(assignment.dueDate) < new Date();
  const isLate = assignment && assignment.lateDeadline && new Date(assignment.lateDeadline) < new Date();

  if (loading) {
    return (
      <div className="assignment-page">
        <div className="loading">Loading assignment...</div>
      </div>
    );
  }

  if (error && !assignment) {
    return (
      <div className="assignment-page">
        <div className="alert alert-error">{error}</div>
        <Link href="/student/courses" className="btn btn-primary">Back to Courses</Link>
      </div>
    );
  }

  if (!assignment) {
    return (
      <div className="assignment-page">
        <div className="loading">Loading assignment...</div>
      </div>
    );
  }

  const getStatusLabel = (status: string) => {
    switch (status) {
      case 'submitted': return 'Submitted';
      case 'graded': return 'Graded';
      case 'pending': return 'Pending';
      case 'late': return 'Late';
      default: return status;
    }
  };

  return (
    <div className="assignment-page">
      <div className="assignment-header">
        <div className="assignment-info">
          <h1>{assignment.title}</h1>
          <div className="course-info">
            <span>{assignment.courseCode}</span>
            <span>{assignment.courseName}</span>
          </div>
          <p>{assignment.description}</p>
          {assignment.instructions && <div className="instructions"><strong>Instructions:</strong> {assignment.instructions}</div>}
          <div className="assignment-meta">
            <div className="meta-item">
              <span className="meta-label">Instructor</span>
              <span>{assignment.lecturerName}</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Due Date</span>
              <span className={isPastDue ? "text-red-600" : ""}>
                {new Date(assignment.dueDate).toLocaleDateString()}
              </span>
            </div>
            {assignment.lateDeadline && (
              <div className="meta-item">
                <span className="meta-label">Late Deadline</span>
                <span className={assignment.lateDeadline && new Date(assignment.lateDeadline) < new Date() ? "text-red-600" : ""}>
                  {new Date(assignment.lateDeadline).toLocaleDateString()}
                </span>
              </div>
            )}
            <div className="meta-item">
              <span className="meta-label">Max Score</span>
              <span>{assignment.maxScore} points</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Weight</span>
              <span>{assignment.weight}%</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Status</span>
              <StatusBadge status={assignment.status} />
            </div>
            <div className="meta-item">
              <span className="meta-label">Allowed File Types</span>
              <span>{assignment.allowedFileTypes.join(", ")}</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Max File Size</span>
              <span>{assignment.maxFileSizeMb} MB</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Max Attempts</span>
              <span>{assignment.maxSubmissionAttempts}</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Allow Resubmission</span>
              <span>{assignment.allowResubmission ? "Yes" : "No"}</span>
            </div>
          </div>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">Assignment submitted successfully! Page will reload...</div>}

      <div className="assignment-content">
        <div className="submission-section">
          <h2>Submit Assignment</h2>

          {assignment.status === 'submitted' || assignment.status === 'graded' ? (
            <div className="submission-status">
              <h3>Already Submitted</h3>
              <p>You have already submitted this assignment.</p>
              <p>Submitted: {assignment.submittedAt ? new Date(assignment.submittedAt).toLocaleString() : 'N/A'}</p>
              {assignment.status === 'graded' && (
                <div className="grade-info">
                  <span className="grade-badge">Grade: {assignment.score} / {assignment.maxScore}</span>
                  <p>{assignment.feedback || 'No feedback provided'}</p>
                </div>
              )}
              {assignment.allowResubmission && (
                <button className="btn btn-primary" onClick={() => setSuccess(false)}>
                  Re-submit Assignment
                </button>
              )}
            </div>
          ) : (
            <form onSubmit={handleSubmit}>
              <div className="form-group">
                <label>Select File</label>
                <input
                  type="file"
                  accept=".pdf,.doc,.docx,.html,.css,.js,.txt,.zip"
                  onChange={handleFileChange}
                />
                {file && (
                  <span className="selected-file">
                    <span>📎</span> {file.name} ({Math.round(file.size / 1024)} KB)
                  </span>
                )}
              </div>

              <div className="form-group">
                <label>Additional Notes</label>
                <textarea
                  value={submissionText}
                  onChange={(e) => setSubmissionText(e.target.value)}
                  rows={4}
                  placeholder="Add any notes for your instructor..."
                />
              </div>

              <div className="form-actions">
                <button type="submit" className="btn btn-primary" disabled={submitting}>
                  {submitting ? 'Submitting...' : 'Submit Assignment'}
                </button>
                <button type="button" className="btn btn-secondary" onClick={() => { setFile(null); setSubmissionText(''); }}>
                  Cancel
                </button>
              </div>
            </form>
          )}

          {assignment.status === 'submitted' && assignment.submittedAt && (
            <div className="submission-status">
              <h3>Submission History</h3>
              <div className="history-item">
                <div className="history-header">
                  <span className="submission-id">Submission #1</span>
                  <span className="submitted-date">
                    {new Date(assignment.submittedAt).toLocaleString()}
                  </span>
                </div>
                <div className="submission-content">
                  <p>File: {assignment.fileUrl ? assignment.fileUrl.split('/').pop() : 'file'} ({Math.round((assignment.fileUrl ? 1024 : 0))} KB)</p>
                </div>
              </div>
            </div>
          )}

          {assignment.status === 'graded' && (
            <div className="graded-summary">
              <h3>Grade: {assignment.score} / {assignment.maxScore}</h3>
              <p>{assignment.feedback || 'No feedback provided'}</p>
            </div>
          )}

          {assignment.attachments && assignment.attachments.length > 0 && (
            <div className="attachments-section">
              <h3>Assignment Attachments</h3>
              <ul className="attachments-list">
                {assignment.attachments.map((att) => (
                  <li key={att.id}>
                    <a href={att.url} target="_blank" rel="noopener noreferrer">
                      {att.filename} ({att.size} KB)
                    </a>
                  </li>
                )}
              </ul>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}