'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listQuestionBanks,
  QuestionBank,
  deleteQuestionBank,
} from '@/lib/api';

export default function QuestionBanksPage() {
  const [banks, setBanks] = useState<QuestionBank[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<string | null>(null);

  useEffect(() => {
    loadBanks();
  }, []);

  const loadBanks = async () => {
    try {
      const res = await listQuestionBanks(1, 50);
      setBanks(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load question banks');
    } finally {
      setLoading(false);
    }
  };

  const handleDelete = async (id: string) => {
    setDeleting(id);
    try {
      await deleteQuestionBank(id);
      setBanks(banks.filter((b) => b.id !== id));
      setDeleting(null);
    } catch (err: any) {
      setError(err.message || 'Failed to delete question bank');
      setDeleting(null);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Question Banks</h1>
        </div>
        <div className="loading">Loading question banks...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Question Banks</h1>
          <p>
            Manage your question banks. Create banks to organize questions by
            course, topic, or difficulty.
          </p>
        </div>
        <div className="header-actions">
          <Link href="/instructor/question-banks/create" className="btn btn-primary">
            <span>+</span> Create Question Bank
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Name</th>
              <th>Description</th>
              <th>Questions</th>
              <th>Public</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {banks.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No question banks found. Create your first bank to organize
                  questions.
                </td>
              </tr>
            ) : (
              banks.map((bank) => (
                <tr key={bank.id}>
                  <td>
                    <Link
                      href={`/instructor/question-banks/${bank.id}`}
                      className="bank-name-link"
                    >
                      {bank.name}
                    </Link>
                  </td>
                  <td>{bank.description || 'No description'}</td>
                  <td>{bank.question_count}</td>
                  <td>
                    <span
                      className={`badge ${bank.is_public ? 'badge-success' : 'badge-secondary'}`}
                    >
                      {bank.is_public ? 'Public' : 'Private'}
                    </span>
                  </td>
                  <td className="actions">
                    <Link
                      href={`/instructor/question-banks/${bank.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button
                      className="btn btn-sm btn-danger"
                      onClick={() => handleDelete(bank.id)}
                      disabled={deleting === bank.id}
                    >
                      {deleting === bank.id ? 'Deleting...' : 'Delete'}
                    </button>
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
