'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { createQuestion, QuestionCreateData } from '@/lib/api';

export default function CreateQuestionPage() {
  const router = useRouter();
  const [formData, setFormData] = useState<QuestionCreateData>({
    instructor_id: '',
    course_id: '',
    title: '',
    question_text: '',
    question_type: 'multiple_choice',
    difficulty: 'medium',
    options: undefined,
    correct_answer: undefined,
    explanation: undefined,
    points: 10,
    tags: undefined,
    is_public: false,
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [options, setOptions] = useState<string[]>(['']);

  const handleChange = (key: keyof QuestionCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleToggle = (key: keyof QuestionCreateData) => {
    setFormData({ ...formData, [key]: !formData[key] });
  };

  const handleQuestionTypeChange = (value: string) => {
    setFormData({
      ...formData,
      question_type: value as QuestionCreateData['question_type'],
    });
    // Reset options when type changes to non-MCQ
    if (value !== 'multiple_choice') {
      setFormData({ ...formData, options: undefined, correct_answer: undefined });
      setOptions(['']);
    }
  };

  const handleOptionChange = (index: number, value: string) => {
    const newOptions = [...options];
    newOptions[index] = value;
    setOptions(newOptions);
    // Build options object for MCQ
    const optionsObj = newOptions
      .filter((opt) => opt.trim())
      .map((opt, i) => ({ text: opt, is_correct: false, order: i }));
    setFormData({
      ...formData,
      options: optionsObj.length > 0 ? optionsObj : undefined,
    });
  };

  const handleCorrectAnswerChange = (value: string) => {
    setFormData({ ...formData, correct_answer: value });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);

    try {
      await createQuestion(formData);
      setSuccess('Question created successfully!');
      setTimeout(() => {
        router.push('/instructor/questions');
      }, 1500);
    } catch (err: any) {
      setError(err.message || 'Failed to create question');
      setLoading(false);
    }
  };

  const addOption = () => {
    setOptions([...options, '']);
  };

  const removeOption = (index: number) => {
    const newOptions = options.filter((_, i) => i !== index);
    setOptions(newOptions);
    const optionsObj = newOptions
      .filter((opt) => opt.trim())
      .map((opt, i) => ({ text: opt, is_correct: false, order: i }));
    setFormData({
      ...formData,
      options: optionsObj.length > 0 ? optionsObj : undefined,
    });
  };

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Create Question</h1>
          <p>
            Create a new question for your question bank. Questions can be
            multiple choice, true/false, short answer, or essay.
          </p>
        </div>
        <div className="header-actions">
          <a href="/instructor/questions" className="btn btn-secondary">
            Cancel
          </a>
        </div>
      </div>

      {success && <div className="alert alert-success">{success}</div>}
      {error && <div className="alert alert-error">{error}</div>}

      <div className="create-card">
        <h2>New Question</h2>
        <form onSubmit={handleSubmit} className="create-form">
          <div className="form-grid">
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
              <label>Course ID (optional)</label>
              <input
                type="text"
                name="course_id"
                value={formData.course_id}
                onChange={(e) => handleChange('course_id', e.target.value)}
                placeholder="e.g. CS101"
              />
            </div>
            <div className="form-group">
              <label>Title</label>
              <input
                type="text"
                name="title"
                value={formData.title}
                onChange={(e) => handleChange('title', e.target.value)}
                placeholder="e.g. What is HTML?"
                required
              />
            </div>
            <div className="form-group">
              <label>Question Text</label>
              <textarea
                name="question_text"
                value={formData.question_text}
                onChange={(e) =>
                  handleChange('question_text', e.target.value)
                }
                rows={4}
                placeholder="Enter the full question text..."
                required
              />
            </div>
            <div className="form-group">
              <label>Question Type</label>
              <select
                name="question_type"
                value={formData.question_type}
                onChange={(e) => handleQuestionTypeChange(e.target.value)}
              >
                <option value="multiple_choice">Multiple Choice</option>
                <option value="true_false">True/False</option>
                <option value="short_answer">Short Answer</option>
                <option value="essay">Essay</option>
              </select>
            </div>
            <div className="form-group">
              <label>Difficulty</label>
              <select
                name="difficulty"
                value={formData.difficulty}
                onChange={(e) => handleChange('difficulty', e.target.value)}
              >
                <option value="easy">Easy</option>
                <option value="medium">Medium</option>
                <option value="hard">Hard</option>
              </select>
            </div>
            <div className="form-group">
              <label>Points</label>
              <input
                type="number"
                name="points"
                value={formData.points}
                onChange={(e) =>
                  handleChange('points', parseInt(e.target.value) || 0)
                }
                min="1"
                required
              />
            </div>
            {formData.question_type === 'multiple_choice' && (
              <div className="form-group">
                <label>Options</label>
                {options.map((opt, index) => (
                  <div key={index} className="option-row">
                    <input
                      type="text"
                      value={opt}
                      onChange={(e) =>
                        handleOptionChange(index, e.target.value)
                      }
                      placeholder={`Option ${index + 1}`}
                    />
                    <button
                      type="button"
                      className="btn btn-sm btn-danger"
                      onClick={() => removeOption(index)}
                      disabled={options.length === 1}
                    >
                      ×
                    </button>
                  </div>
                ))}
                <button
                  type="button"
                  className="btn btn-sm btn-secondary"
                  onClick={addOption}
                >
                  + Add Option
                </button>
              </div>
            )}
            {!formData.question_type ||
            formData.question_type === 'multiple_choice' ? (
              <div className="form-group">
                <label>Correct Answer</label>
                <input
                  type="text"
                  name="correct_answer"
                  value={formData.correct_answer || ''}
                  onChange={(e) => handleCorrectAnswerChange(e.target.value)}
                  placeholder="Enter the correct answer text"
                />
              </div>
            ) : null}
            <div className="form-group">
              <label>Explanation (optional)</label>
              <textarea
                name="explanation"
                value={formData.explanation || ''}
                onChange={(e) =>
                  handleChange('explanation', e.target.value)
                }
                rows={3}
                placeholder="Explain the answer..."
              />
            </div>
            <div className="form-group">
              <label>Tags (comma-separated)</label>
              <input
                type="text"
                name="tags"
                value={formData.tags?.join(', ') || ''}
                onChange={(e) =>
                  handleChange(
                    'tags',
                    e.target.value
                      ? e.target.value.split(',').map((t) => t.trim())
                    : undefined,
                  )
                }
                placeholder="e.g. html, web, basics"
              />
            </div>
            <div className="form-group">
              <label>Public Question</label>
              <input
                type="checkbox"
                name="is_public"
                checked={formData.is_public}
                onChange={() => handleToggle('is_public')}
              />
              <span className="hint">
                Make this question visible to other instructors.
              </span>
            </div>
          </div>
          <div className="form-actions">
            <button type="submit" className="btn btn-primary" disabled={loading}>
              {loading ? 'Creating...' : 'Create Question'}
            </button>
            <a href="/instructor/questions" className="btn btn-secondary">
              Cancel
            </a>
          </div>
        </form>
      </div>
    </div>
  );
}
