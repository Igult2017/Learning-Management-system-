'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { bulkMarkSubmissions, AIBulkMarkingRequest } from '@/lib/api';

export default function BulkMarkPage() {
  const router = useRouter();
  const [formData, setFormData] = useState<AIBulkMarkingRequest>({
    assignment_id: '',
    submission_ids: '',
    provider_type: 'gemini',
    grading_criteria: '',
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<AIBulkMarkingResponse | null>(null);

  const handleChange = (key: keyof AIBulkMarkingRequest, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setResult(null);

    try {
      const submissionIds = formData.submission_ids
        ? formData.submission_ids.split(',').map((id) => id.trim())
        : [];
      const response = await bulkMarkSubmissions({
        ...formData,
        submission_ids: submissionIds,
      });
      setResult(response);
    } catch (err: any) {
      setError(err.message || 'Failed to mark submissions');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Bulk Mark with AI</h1>
        </div>
        <div className="loading">Marking submissions with AI...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Bulk Mark with AI</h1>
          <p>
            Use AI to automatically grade student submissions. Select an
            assignment, provide submission IDs, and let AI grade them based on
            your criteria.
          </p>
        </div>
        <div className="header-actions">
          <a href="/instructor/courses" className="btn btn-secondary">
            Back to Courses
          </a>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="create-card">
        <h2>Bulk Mark Submissions</h2>
        <form onSubmit={handleSubmit} className="create-form">
          <div className="form-grid">
            <div className="form-group">
              <label>Assignment ID</label>
              <input
                type="text"
                name="assignment_id"
                value={formData.assignment_id}
                onChange={(e) => handleChange('assignment_id', e.target.value)}
                placeholder="e.g. assign-123"
                required
              />
            </div>
            <div className="form-group">
              <label>Submission IDs (comma-separated)</label>
              <input
                type="text"
                name="submission_ids"
                value={formData.submission_ids}
                onChange={(e) => handleChange('submission_ids', e.target.value)}
                placeholder="e.g. sub-1, sub-2, sub-3"
                required
              />
              <p className="hint">
                Comma-separated list of submission IDs to grade.
              </p>
            </div>
            <div className="form-group">
              <label>Grading Criteria (optional)</label>
              <textarea
                name="grading_criteria"
                value={formData.grading_criteria}
                onChange={(e) =>
                  handleChange('grading_criteria', e.target.value)
                }
                rows={4}
                placeholder="Describe what constitutes a good answer..."
              />
              <p className="hint">
                Provide grading rubric or criteria to guide AI marking.
              </p>
            </div>
            <div className="form-group">
              <label>AI Provider</label>
              <select
                name="provider_type"
                value={formData.provider_type}
                onChange={(e) =>
                  handleChange('provider_type', e.target.value as any)
                }
              >
                <option value="gemini">Google Gemini</option>
                <option value="deepseek">DeepSeek</option>
                <option value="chatgpt">OpenAI ChatGPT</option>
                <option value="claude">Anthropic Claude</option>
              </select>
            </div>
          </div>
          <div className="form-actions">
            <button type="submit" className="btn btn-primary" disabled={loading}>
              {loading ? 'Marking...' : 'Mark Submissions'}
            </button>
            <a href="/instructor/courses" className="btn btn-secondary">
              Cancel
            </a>
          </div>
        </form>
      </div>

      {result && (
        <div className="create-card">
          <h2>Marking Results</h2>
          <div className="result-info">
            <span className="badge">Provider: {result.provider_used}</span>
            <span className="badge">Tokens: {result.tokens_used}</span>
            <span className="badge">Submissions: {result.results.length}</span>
          </div>
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Student</th>
                  <th>Score</th>
                  <th>Max Score</th>
                  <th>AI Confidence</th>
                  <th>Feedback</th>
                </tr>
              </thead>
              <tbody>
                {result.results.map((r) => (
                  <tr key={r.submission_id}>
                    <td>{r.student_name}</td>
                    <td>{r.score}</td>
                    <td>{r.max_score}</td>
                    <td>
                      {(r.ai_confidence * 100).toFixed(0)}%
                    </td>
                    <td>{r.feedback}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </div>
  );
}
