'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  getQuestionBank,
  listQuestionsInBank,
  QuestionBank,
  Question,
  addQuestionToLibrary,
} from '@/lib/api';

export default function QuestionBankPage({
  params,
}: {
  params: { bankId: string };
}) {
  const [bank, setBank] = useState<QuestionBank | null>(null);
  const [questions, setQuestions] = useState<Question[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [addingToLibrary, setAddingToLibrary] = useState<string | null>(null);

  useEffect(() => {
    loadBank();
    loadQuestions();
  }, [params.bankId]);

  const loadBank = async () => {
    try {
      const res = await getQuestionBank(params.bankId);
      setBank(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load question bank');
    } finally {
      setLoading(false);
    }
  };

  const loadQuestions = async () => {
    try {
      const res = await listQuestionsInBank(params.bankId);
      setQuestions(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load questions');
    }
  };

  const handleAddToLibrary = async (questionId: string) => {
    setAddingToLibrary(questionId);
    try {
      await addQuestionToLibrary(questionId);
      setQuestions(
        questions.map((q) =>
          q.id === questionId ? { ...q, is_public: true } : q
        ),
      );
    } catch (err: any) {
      setError(err.message || 'Failed to add question to library');
    } finally {
      setAddingToLibrary(null);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Question Bank</h1>
        </div>
        <div className="loading">Loading question bank...</div>
      </div>
    );
  }

  if (!bank) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Question Bank</h1>
        </div>
        {error && <div className="alert alert-error">{error}</div>}
        <a href="/instructor/question-banks" className="btn btn-primary">
          Back to Banks
        </a>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>{bank.name}</h1>
          <p>{bank.description || 'No description'}</p>
        </div>
        <div className="header-actions">
          <a href="/instructor/question-banks" className="btn btn-secondary">
            Back to Banks
          </a>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="bank-details">
        <div className="detail-card">
          <h3>Bank Details</h3>
          <div className="detail-row">
            <span className="detail-label">Name:</span>
            <span>{bank.name}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Description:</span>
            <span>{bank.description || 'No description'}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Questions:</span>
            <span>{bank.question_count}</span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Visibility:</span>
            <span
              className={`badge ${bank.is_public ? 'badge-success' : 'badge-secondary'}`}
            >
              {bank.is_public ? 'Public' : 'Private'}
            </span>
          </div>
          <div className="detail-row">
            <span className="detail-label">Created:</span>
            <span>{new Date(bank.created_at).toLocaleDateString()}</span>
          </div>
        </div>
      </div>

      <div className="questions-section">
        <h2>Questions in Bank ({questions.length})</h2>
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
                    No questions in this bank yet. Add questions to build your
                    library.
                  </td>
                </tr>
              ) : (
                questions.map((q) => (
                  <tr key={q.id}>
                    <td>{q.title}</td>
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
                      {!q.is_public ? (
                        <button
                          className="btn btn-sm btn-primary"
                          onClick={() => handleAddToLibrary(q.id)}
                          disabled={addingToLibrary === q.id}
                        >
                          {addingToLibrary === q.id
                            ? 'Adding...'
                            : 'Add to Library'}
                        </button>
                      ) : (
                        <span className="badge badge-success">In Library</span>
                      )}
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
