'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import {
  generatePracticeExercise,
  AIPracticeExerciseRequest,
} from '@/lib/api';

export default function GeneratePracticePage() {
  const router = useRouter();
  const [formData, setFormData] = useState<AIPracticeExerciseRequest>({
    course_id: '',
    topic: '',
    question_type: 'multiple_choice',
    difficulty: 'medium',
    num_questions: 10,
    provider_type: 'gemini',
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<AIPracticeExerciseResponse | null>(
    null,
  );

  const handleChange = (key: keyof AIPracticeExerciseRequest, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleNumQuestionsChange = (value: string) => {
    setFormData({ ...formData, num_questions: parseInt(value) || 10 });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setResult(null);

    try {
      const response = await generatePracticeExercise(formData);
      setResult(response);
    } catch (err: any) {
      setError(err.message || 'Failed to generate practice exercise');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Generate Practice Exercise</h1>
        </div>
        <div className="loading">Generating practice exercise...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Generate Practice Exercise</h1>
          <p>
            Create AI-generated practice exercises for your students. Select a
            course, topic, and difficulty level to create a custom practice
            exercise.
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
        <h2>Create Practice Exercise</h2>
        <form onSubmit={handleSubmit} className="create-form">
          <div className="form-grid">
            <div className="form-group">
              <label>Course ID</label>
              <input
                type="text"
                name="course_id"
                value={formData.course_id}
                onChange={(e) => handleChange('course_id', e.target.value)}
                placeholder="e.g. CS101"
                required
              />
            </div>
            <div className="form-group">
              <label>Topic (optional)</label>
              <input
                type="text"
                name="topic"
                value={formData.topic}
                onChange={(e) => handleChange('topic', e.target.value)}
                placeholder="e.g. Loops, Functions, Arrays"
              />
            </div>
            <div className="form-group">
              <label>Question Type</label>
              <select
                name="question_type"
                value={formData.question_type}
                onChange={(e) =>
                  handleChange('question_type', e.target.value as any)
                }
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
              <label>Number of Questions</label>
              <input
                type="number"
                name="num_questions"
                value={formData.num_questions}
                onChange={(e) => handleNumQuestionsChange(e.target.value)}
                min="1"
                max="50"
                required
              />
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
              {loading ? 'Generating...' : 'Generate Exercise'}
            </button>
            <a href="/instructor/courses" className="btn btn-secondary">
              Cancel
            </a>
          </div>
        </form>
      </div>

      {result && (
        <div className="create-card">
          <h2>Practice Exercise: {result.title}</h2>
          <div className="result-info">
            <span className="badge">Provider: {result.provider_used}</span>
            <span className="badge">Tokens: {result.tokens_used}</span>
          </div>
          <div className="questions-list">
            {result.questions.map((q, i) => (
              <div key={i} className="question-card">
                <h3>{q.title}</h3>
                <p>{q.question_text}</p>
                {q.options && (
                  <div className="options">
                    {q.options.map((opt: string, idx: number) => (
                      <div key={idx}>
                        <input type="radio" name={`pq${i}`} value={opt} />
                        <label>{opt}</label>
                      </div>
                    ))}
                  </div>
                )}
                <div className="question-meta">
                  <span className="badge">Type: {q.question_type}</span>
                  <span className="badge">Difficulty: {q.difficulty}</span>
                  <span className="badge">Points: {q.points}</span>
                </div>
                {q.explanation && (
                  <div className="explanation">
                    <strong>Explanation:</strong> {q.explanation}
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
