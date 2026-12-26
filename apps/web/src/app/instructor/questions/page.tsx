'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { listQuestions, Question } from '@/lib/api';

export default function QuestionsPage() {
  const [questions, setQuestions] = useState<Question[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadQuestions();
  }, []);

  const loadQuestions = async () => {
    try {
      const res = await listQuestions(1, 50);
      setQuestions(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load questions');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Questions</h1>
        </div>
        <div className="loading">Loading questions...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Questions</h1>
          <p>
            Browse all questions in your library. Questions can be reused across
            courses and added to exams or quizzes.
          </p>
        </div>
        <div className="header-actions">
          <Link href="/instructor/questions/create" className="btn btn-primary">
            <span>+</span> Create Question
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Title</th>
              <th>Type</th>
              <th>Difficulty</th>
              <th>Points</th>
              <th>In Library</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {questions.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No questions found. Create your first question to build your
                  library.
                </td>
              </tr>
            ) : (
              questions.map((q) => (
                <tr key={q.id}>
                  <td>
                    <Link href={`/instructor/questions/${q.id}`}>
                      {q.title}
                    </Link>
                  </td>
                  <td>
                    <span className={`badge badge-type-${q.question_type}`}>
                      {q.question_type.replace(/_/g, ' ').toUpperCase()}
                    </span>
                  </td>
                  <td>
                    <span className={`badge badge-diff-${q.difficulty}`}>
                      {q.difficulty.toUpperCase()}
                    </span>
                  </td>
                  <td>{q.points}</td>
                  <td>
                    <span className={`badge ${q.is_public ? 'badge-success' : 'badge-secondary'}`}>
                      {q.is_public ? 'Yes' : 'No'}
                    </span>
                  </td>
                  <td>
                    <Link href={`/instructor/questions/${q.id}`} className="btn btn-sm btn-primary">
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
  );
}
