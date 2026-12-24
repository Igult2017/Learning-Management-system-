'use client';

import { useState } from 'react';
import { createCourse } from '@/lib/api';

interface FormData {
  title: string;
  code: string;
  description: string;
  credits: string;
  course_book: string;
  syllabus: string;
  course_outline: string;
  requirements: string;
  pass_points: string;
  materials: string;
}

export default function CreateCoursePage() {
  const [form, setForm] = useState<FormData>({
    title: '',
    code: '',
    description: '',
    credits: '',
    course_book: '',
    syllabus: '',
    course_outline: '',
    requirements: '',
    pass_points: '',
    materials: '',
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
      const materialsList = form.materials
        .split(',')
        .map((m) => m.trim())
        .filter(Boolean);

      await createCourse({
        title: form.title,
        code: form.code,
        description: form.description,
        credits: parseInt(form.credits) || 0,
        course_book: form.course_book,
        syllabus: form.syllabus,
        course_outline: form.course_outline,
        requirements: form.requirements,
        pass_points: parseInt(form.pass_points) || 0,
        materials: materialsList,
      });

      setSuccess(true);
      setLoading(false);
    } catch (err: any) {
      setError(err.message || 'Failed to create course');
      setLoading(false);
    }
  };

  return (
    <div className="create-course-page">
      <div className="page-header">
        <h1>Create New Course</h1>
        <p>Set up your course with all required materials and settings.</p>
      </div>

      {success && (
        <div className="alert alert-success">
          Course created successfully!
        </div>
      )}

      {error && (
        <div className="alert alert-error">
          {error}
        </div>
      )}

      <form onSubmit={handleSubmit} className="create-course-form">
        <div className="form-section">
          <h2>Basic Information</h2>
          <div className="form-group">
            <label>Course Title</label>
            <input
              type="text"
              name="title"
              value={form.title}
              onChange={(e) => handleChange('title', e.target.value)}
              placeholder="e.g. Introduction to Computer Science"
              required
            />
          </div>
          <div className="form-group">
            <label>Course Code</label>
            <input
              type="text"
              name="code"
              value={form.code}
              onChange={(e) => handleChange('code', e.target.value)}
              placeholder="e.g. CS101"
              required
            />
          </div>
          <div className="form-group">
            <label>Description</label>
            <textarea
              name="description"
              value={form.description}
              onChange={(e) => handleChange('description', e.target.value)}
              rows={4}
              placeholder="Describe what this course covers..."
              required
            />
          </div>
          <div className="form-group">
            <label>Credits</label>
            <input
              type="number"
              name="credits"
              value={form.credits}
              onChange={(e) => handleChange('credits', e.target.value)}
              min="1"
              max="12"
              required
            />
          </div>
        </div>

        <div className="form-section">
          <h2>Course Materials</h2>
          <div className="form-group">
            <label>Course Book</label>
            <textarea
              name="course_book"
              value={form.course_book}
              onChange={(e) => handleChange('course_book', e.target.value)}
              rows={4}
              placeholder="Specify the required course book or textbook..."
            />
          </div>
          <div className="form-group">
            <label>Syllabus</label>
            <textarea
              name="syllabus"
              value={form.syllabus}
              onChange={(e) => handleChange('syllabus', e.target.value)}
              rows={6}
              placeholder="Outline the course syllabus and topics to be covered..."
            />
          </div>
          <div className="form-group">
            <label>Course Outline</label>
            <textarea
              name="course_outline"
              value={form.course_outline}
              onChange={(e) => handleChange('course_outline', e.target.value)}
              rows={6}
              placeholder="Provide a detailed week-by-week course outline..."
            />
          </div>
          <div className="form-group">
            <label>Requirements</label>
            <textarea
              name="requirements"
              value={form.requirements}
              onChange={(e) => handleChange('requirements', e.target.value)}
              rows={4}
              placeholder="List prerequisites and requirements for this course..."
            />
          </div>
          <div className="form-group">
            <label>Pass Points (minimum score to pass)</label>
            <input
              type="number"
              name="pass_points"
              value={form.pass_points}
              onChange={(e) => handleChange('pass_points', e.target.value)}
              min="0"
              max="100"
              placeholder="e.g. 60"
            />
          </div>
          <div className="form-group">
            <label>Additional Materials (comma-separated)</label>
            <input
              type="text"
              name="materials"
              value={form.materials}
              onChange={(e) => handleChange('materials', e.target.value)}
              placeholder="e.g. Lab manual, Reading packet, Software license"
            />
            <p className="hint">Enter material names separated by commas.</p>
          </div>
        </div>

        <div className="form-actions">
          <button type="submit" className="btn btn-primary" disabled={loading}>
            {loading ? 'Creating...' : 'Create Course'}
          </button>
        </div>
      </form>
    </div>
  );
}