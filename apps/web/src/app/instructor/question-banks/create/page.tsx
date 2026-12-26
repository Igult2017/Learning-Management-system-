'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { createQuestionBank, QuestionBankCreateData } from '@/lib/api';

export default function CreateQuestionBankPage() {
  const router = useRouter();
  const [formData, setFormData] = useState<QuestionBankCreateData>({
    instructor_id: '',
    course_id: '',
    name: '',
    description: '',
    is_public: false,
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  const handleChange = (key: keyof QuestionBankCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleToggle = (key: keyof QuestionBankCreateData) => {
    setFormData({ ...formData, [key]: !formData[key] });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);

    try {
      await createQuestionBank(formData);
      setSuccess('Question bank created successfully!');
      setTimeout(() => {
        router.push('/instructor/question-banks');
      }, 1500);
    } catch (err: any) {
      setError(err.message || 'Failed to create question bank');
      setLoading(false);
    }
  };

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Create Question Bank</h1>
          <p>
            Create a new question bank to organize and reuse questions across
            your courses.
          </p>
        </div>
        <div className="header-actions">
          <a href="/instructor/question-banks" className="btn btn-secondary">
            Cancel
          </a>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      <div className="create-card">
        <h2>New Question Bank</h2>
        <form onSubmit={handleSubmit} className="create-form">
          <div className="form-grid">
            <div className="form-group">
              <label>Bank Name</label>
              <input
                type="text"
                name="name"
                value={formData.name}
                onChange={(e) => handleChange('name', e.target.value)}
                placeholder="e.g. CS101 Midterm Questions"
                required
              />
            </div>
            <div className="form-group">
              <label>Description</label>
              <textarea
                name="description"
                value={formData.description}
                onChange={(e) => handleChange('description', e.target.value)}
                rows={4}
                placeholder="Describe what this question bank contains..."
              />
            </div>
            <div className="form-group">
              <label>Course ID (optional)</label>
              <input
                type="text"
                name="course_id"
                value={formData.course_id}
                onChange={(e) => handleChange('course_id', e.target.value)}
                placeholder="e.g. CS101"
              />
              <p className="hint">
                Leave blank for a global bank accessible across all courses.
              </p>
            </div>
            <div className="form-group">
              <label>Instructor ID</label>
              <input
                type="text"
                name="instructor_id"
                value={formData.instructor_id}
                onChange={(e) => handleChange('instructor_id', e.target.value)}
                required
              />
            </div>
            <div className="form-group">
              <label>Public Bank</label>
              <input
                type="checkbox"
                name="is_public"
                checked={formData.is_public}
                onChange={() => handleToggle('is_public')}
              />
              <span className="hint">
                Make this bank visible to other instructors.
              </span>
            </div>
          </div>
          <div className="form-actions">
            <button type="submit" className="btn btn-primary" disabled={loading}>
              {loading ? 'Creating...' : 'Create Question Bank'}
            </button>
            <a
              href="/instructor/question-banks"
              className="btn btn-secondary"
            >
              Cancel
            </a>
          </div>
        </form>
      </div>
    </div>
  );
}
