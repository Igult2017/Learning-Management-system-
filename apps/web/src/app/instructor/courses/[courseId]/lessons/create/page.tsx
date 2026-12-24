'use client';

import { useState } from 'react';
import { createLesson } from '@/lib/api';

interface FormData {
  title: string;
  introduction: string;
  notes: string;
  examples: string;
  resources: string;
  youtube_urls: string;
  article_urls: string;
  book_references: string;
}

export default function CreateLessonPage() {
  const [form, setForm] = useState<FormData>({
    title: '',
    introduction: '',
    notes: '',
    examples: '',
    resources: '',
    youtube_urls: '',
    article_urls: '',
    book_references: '',
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<boolean>(false);

  const handleChange = (key: keyof FormData, value: string) => {
    setForm({ ...form, [key]: value });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);

    try {
      await createLesson('course-1', {
        title: form.title,
        content: form.notes,
        introduction: form.introduction,
        notes: form.notes,
        examples: form.examples,
        resources: form.resources.split(',').filter(Boolean),
        youtube_urls: form.youtube_urls.split(',').filter(Boolean),
        article_urls: form.article_urls.split(',').filter(Boolean),
        book_references: form.book_references.split(',').filter(Boolean),
      });

      setSuccess(true);
      setLoading(false);
    } catch (err: any) {
      setError(err.message || 'Failed to create lesson');
      setLoading(false);
    }
  };

  return (
    <div className="create-lesson-page">
      <div className="page-header">
        <h1>Create New Lesson</h1>
        <p>Build your lesson with notes, examples, and multimedia resources.</p>
      </div>

      {success && (
        <div className="alert alert-success">
          Lesson created successfully!
        </div>
      )}

      {error && (
        <div className="alert alert-error">
          {error}
        </div>
      )}

      <form onSubmit={handleSubmit} className="create-lesson-form">
        <div className="form-section">
          <h2>Lesson Details</h2>
          <div className="form-group">
            <label>Lesson Title</label>
            <input
              type="text"
              name="title"
              value={form.title}
              onChange={(e) => handleChange('title', e.target.value)}
              placeholder="e.g. Introduction to HTML"
              required
            />
          </div>
          <div className="form-group">
            <label>Introduction</label>
            <textarea
              name="introduction"
              value={form.introduction}
              onChange={(e) => handleChange('introduction', e.target.value)}
              rows={4}
              placeholder="Introduce the lesson topic and learning objectives..."
              required
            />
          </div>
        </div>

        <div className="form-section">
          <h2>Content</h2>
          <div className="form-group">
            <label>Notes</label>
            <textarea
              name="notes"
              value={form.notes}
              onChange={(e) => handleChange('notes', e.target.value)}
              rows={8}
              placeholder="Write your lesson notes and key concepts..."
              required
            />
          </div>
          <div className="form-group">
            <label>Examples</label>
            <textarea
              name="examples"
              value={form.examples}
              onChange={(e) => handleChange('examples', e.target.value)}
              rows={6}
              placeholder="Provide practical examples and code samples..."
            />
          </div>
        </div>

        <div className="form-section">
          <h2>Resources</h2>
          <div className="form-group">
            <label>Resource Links (comma-separated)</label>
            <input
              type="text"
              name="resources"
              value={form.resources}
              onChange={(e) => handleChange('resources', e.target.value)}
              placeholder="e.g. https://example.com/resource1, https://example.com/resource2"
            />
          </div>
          <div className="form-group">
            <label>YouTube Video URLs (comma-separated)</label>
            <input
              type="text"
              name="youtube_urls"
              value={form.youtube_urls}
              onChange={(e) => handleChange('youtube_urls', e.target.value)}
              placeholder="e.g. https://youtube.com/watch?v=xxx, https://youtu.be/yyy"
            />
            <p className="hint">Embedded YouTube videos will be displayed in the lesson player.</p>
          </div>
          <div className="form-group">
            <label>Article URLs (comma-separated)</label>
            <input
              type="text"
              name="article_urls"
              value={form.article_urls}
              onChange={(e) => handleChange('article_urls', e.target.value)}
              placeholder="e.g. https://example.com/article1, https://example.com/article2"
            />
          </div>
          <div className="form-group">
            <label>Book References (comma-separated)</label>
            <input
              type="text"
              name="book_references"
              value={form.book_references}
              onChange={(e) => handleChange('book_references', e.target.value)}
              placeholder="e.g. Clean Code by Robert Martin, Design Patterns by Gamma et al."
            />
          </div>
        </div>

        <div className="form-actions">
          <button type="submit" className="btn btn-primary" disabled={loading}>
            {loading ? 'Creating...' : 'Create Lesson'}
          </button>
        </div>
      </form>
    </div>
  );
}