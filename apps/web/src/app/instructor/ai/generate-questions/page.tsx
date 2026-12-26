'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import {
  generateQuestions,
  AIQuestionGenerationRequest,
} from '@/lib/api';

export default function GenerateQuestionsPage() {
  const router = useRouter();
  const [formData, setFormData] = useState<AIQuestionGenerationRequest>({
    course_id: '',
    material_ids: '',
    topic: '',
    question_type: 'multiple_choice',
    difficulty: 'medium',
    num_questions: 5,
    provider_type: 'gemini',
  });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<AIQuestionGenerationResponse | null>(
    null,
  );

  const handleChange = (key: keyof AIQuestionGenerationRequest, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handleNumQuestionsChange = (value: string) => {
    setFormData({ ...formData, num_questions: parseInt(value) || 5 });
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setResult(null);

    try {
      const materialIds = formData.material_ids
        ? formData.material_ids.split(',').map((m) => m.trim())
        : [];
      const response = await generateQuestions({
        ...formData,
        material_ids: materialIds,
      });
      setResult(response);
    } catch (err: any) {
      setError(err.message || 'Failed to generate questions');
    } finally {
      setLoading(false);
    }
  };

  const handleImportQuestion = (question: any) => {
    // In a full implementation, this would add the question to the question bank
    setError(`Question "${question.title}" would be added to question bank.`);
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Generate Questions with AI</h1>
        </div>
        <div className="loading">Generating questions...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Generate Questions with AI</h1>
          <p>
            Use AI to generate questions from course materials. Select a
            provider, specify the topic, and let AI create quiz or exam
            questions for you.
          </p>
        </div>
        <div className="header-actions">
          <a href="/instructor/questions" className="btn btn-secondary">
            Back to Questions
          </a>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="create-card">
        <h2>Generate AI Questions</h2>
        <form onSubmit={handleSubmit} className="create-form">
          <div className="form-grid">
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
              <label>Material IDs (comma-separated)</label>
              <input
                type="text"
                name="material_ids"
                value={formData.material_ids}
                onChange={(e) => handleChange('material_ids', e.target.value)}
                placeholder="e.g. mat-1, mat-2, mat-3"
              />
              <p className="hint">
                Provide material IDs to generate questions based on specific
                course materials.
              </p>
            </div>
            <div className="form-group">
              <label>Topic (optional)</label>
              <input
                type="text"
                name="topic"
                value={formData.topic}
                onChange={(e) => handleChange('topic', e.target.value)}
                placeholder="e.g. HTML basics, CSS selectors"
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
              {loading ? 'Generating...' : 'Generate Questions'}
            </button>
            <a href="/instructor/questions" className="btn btn-secondary">
              Cancel
            </a>
          </div>
        </form>
      </div>

      {result && (
        <div className="create-card">
          <h2>Generated Questions</h2>
          <div className="result-info">
            <span className="badge">Provider: {result.provider_used}</span>
            <span className="badge">Model: {result.model_used}</span>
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
                        <input type="radio" name={`q${i}`} value={opt} />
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
                <button
                  className="btn btn-sm btn-primary"
                  onClick={() => handleImportQuestion(q)}
                >
                  Add to Question Bank
                </button>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
