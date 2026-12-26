'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listQuestions,
  Question,
  addQuestionToBank,
  AddQuestionToBankData,
} from '@/lib/api';

export default function LibraryPage() {
  const [questions, setQuestions] = useState<Question[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [addingToBank, setAddingToBank] = useState<string | null>(null);
  const [selectedBankId, setSelectedBankId] = useState<string>('');
  const [bankIds, setBankIds] = useState<string[]>([]);

  useEffect(() => {
    loadQuestions();
  }, []);

  const loadQuestions = async () => {
    try {
      const res = await listQuestions(1, 100, { is_public: true });
      setQuestions(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load library questions');
    } finally {
      setLoading(false);
    }
  };

  const handleAddToBank = async (questionId: string) => {
    if (!selectedBankId) {
      setError('Please select a question bank first');
      return;
    }
    setAddingToBank(questionId);
    try {
      await addQuestionToBank(selectedBankId, {
        question_id: questionId,
        order_index: 0,
      });
      setQuestions(
        questions.filter((q) => q.id !== questionId),
      );
    } catch (err: any) {
      setError(err.message || 'Failed to add question to bank');
    } finally {
      setAddingToBank(null);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Question Library</h1>
        </div>
        <div className="loading">Loading library...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Question Library</h1>
          <p>
            Browse public questions from all instructors. Add questions to your
            question banks to reuse them across your courses.
          </p>
        </div>
        <div className="header-actions">
          <Link href="/instructor/questions" className="btn btn-secondary">
            My Questions
          </Link>
          <Link href="/instructor/question-banks" className="btn btn-primary">
            <span>+</span> Manage Banks
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="library-controls">
        <div className="bank-selector">
          <label>Add questions to bank:</label>
          <select
            name="bank_id"
            value={selectedBankId}
            onChange={(e) => setSelectedBankId(e.target.value)}
          >
            <option value="">-- Select a question bank --</option>
            {bankIds.map((bid) => (
              <option key={bid} value={bid}>
                Bank {bid.slice(0, 8)}
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Title</th>
              <th>Type</th>
              <th>Difficulty</th>
              <th>Points</th>
              <th>Author</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {questions.length === 0 ? (
              <tr>
                <td colSpan={6} className="empty">
                  No public questions in the library. Be the first to share
                  your questions!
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
                  <td>{q.instructor_id}</td>
                  <td>
                    {!selectedBankId ? (
                      <span className="badge badge-secondary">
                        Select bank
                      </span>
                    ) : addingToBank === q.id ? (
                      <span className="badge badge-secondary">Adding...</span>
                    ) : (
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={() => handleAddToBank(q.id)}
                      >
                        Add to Bank
                      </button>
                    )}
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
