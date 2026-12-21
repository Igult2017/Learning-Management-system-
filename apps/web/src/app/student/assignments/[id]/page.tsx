'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface Assignment {
  id: string;
  title: string;
  description: string;
  courseId: EntityId;
  courseName: string;
  courseCode: string;
  lecturerName: string;
  dueDate: string;
  maxScore: number;
  status: 'pending' | 'submitted' | 'graded';
  submittedAt?: string;
  gradedAt?: string;
  score?: number;
  feedback?: string;
  fileUrl?: string;
}

interface SubmissionHistory {
  id: string;
  submittedAt: string;
  score?: number;
  feedback?: string;
}

export default function AssignmentPage() {
  const [assignment, setAssignment] = useState<Assignment | null>(null);
  const [file, setFile] = useState<File | null>(null);
  const [submissionText, setSubmissionText] = useState('');
  const [loading, setLoading] = useState(false);
  const [success, setSuccess] = useState(false);
  const [error, setError] = useState('');

  // Mock data - in production, this comes from API
  const mockAssignment: Assignment = {
    id: 'assignment-1',
    title: 'Assignment 1: Introduction to HTML',
    description: 'Create a simple HTML webpage that demonstrates your understanding of HTML structure, semantic elements, and basic CSS styling.',
    courseId: 'course-1',
    courseName: 'Introduction to Computer Science',
    courseCode: 'CS101',
    lecturerName: 'Dr. Sarah Martinez',
    dueDate: new Date(Date.now() + 86400000 * 3).toISOString(),
    maxScore: 100,
    status: 'submitted',
    submittedAt: new Date(Date.now() - 86400000).toISOString(),
    gradedAt: new Date(Date.now() - 86400000).toISOString(),
    score: 87,
    feedback: 'Great work! Your HTML structure is clean and your CSS styling is well-applied. Consider adding more semantic elements in future assignments.',
    fileUrl: '/uploads/submissions/assignment-1.html',
  };

  useEffect(() => {
    setAssignment(mockAssignment);
  }, []);

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files && e.target.files[0]) {
      setFile(e.target.files[0]);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    
    try {
      // Simulate API call
      await new Promise(resolve => setTimeout(resolve, 1500));
      
      setSuccess(true);
      setLoading(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to submit assignment');
      setLoading(false);
    }
  };

  const getStatusLabel = (status: string) => {
    switch (status) {
      case 'submitted': return 'Submitted';
      case 'graded': return 'Graded';
      case 'pending': return 'Pending';
      default: return status;
    }
  };

  if (!assignment) {
    return (
      <div className="assignment-page">
        <div className="loading">Loading assignment...</div>
      </div>
    </div>
  );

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
          <div className="assignment-meta">
            <div className="meta-item">
              <span className="meta-label">Instructor</span>
              <span>{assignment.lecturerName}</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Due Date</span>
              <span>{new Date(assignment.dueDate).toLocaleDateString()}</span>
            </div>
            <div className="meta-item">
              <span className="meta-label">Max Score</span>
              <span>{assignment.maxScore} points</span>
            </div>
          </div>
        </div>
      </div>

      <div className="assignment-content">
        <div className="submission-section">
          <h2>Submit Assignment</h2>
          
          {assignment.status === 'submitted' || assignment.status === 'graded' ? (
            <div className="submission-status">
              <h3>Already Submitted</h3>
              <p>You have already submitted this assignment.</p>
              <p>Submitted: {new Date(assignment.submittedAt!).toLocaleString()}</p>
              {assignment.status === 'graded' && (
                <div className="grade-info">
                  <span className="grade-badge">Grade: {assignment.score}</span>
                  <p>{assignment.feedback}</p>
                </div>
              )}
              <button className="btn btn-primary" onClick={() => setLoading(true)}>
                Re-submit Assignment
              </button>
            </div>
          ) : (
            <form onSubmit={handleSubmit}>
              <div className="form-group">
                <label>Select File</label>
                <input
                  type="file"
                  accept=".pdf,.doc,.docx,.html,.css,.js,.txt,.zip"
                  onChange={(e) => setFile(e.target.files?.[0])}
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
                <button className="btn btn-primary" type="submit" disabled={loading}>
                  {loading ? 'Submitting...' : 'Submit Assignment'}
                </button>
                <button className="btn btn-secondary" type="button">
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
                  <span className="submission-id">Submission #{submission.id}</span>
                  <span className="submitted-date">
                    {new Date(submission.submittedAt!).toLocaleString()}
                  </span>
                </div>
                <div className="submission-content">
                  <p>File: {assignment.fileUrl ? submission.fileUrl.split('/').pop() : 'file'} ({submission.file_size || '0'} KB)</p>
                </div>
              </div>
            </div>
          )}
          
          {submission.status === 'graded' && (
            <div className="graded-summary">
              <h3>Grade: {submission.score} / {submission.maxScore}</h3>
              <p>{submission.feedback}</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}

interface AssignmentSubmissionSummary {
  id: string;
  assignmentId: EntityId;
  assignmentTitle: string;
  courseId: EntityId;
  courseName: string;
  studentId: EntityId;
  studentName: string;
  studentEmail: string;
  status: 'submitted' | 'graded' | 'pending';
  submittedAt?: Date;
  gradedAt?: Date;
  score?: number;
  maxScore?: number;
  submissionId: EntityId;
}