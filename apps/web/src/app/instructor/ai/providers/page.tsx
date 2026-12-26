'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listAIProviders,
  configureAIProvider,
  deleteAIProvider,
  testAIProvider,
  AIProvider,
  AIProviderConfig,
} from '@/lib/api';

export default function AIProvidersPage() {
  const [providers, setProviders] = useState<AIProvider[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [formData, setFormData] = useState<AIProviderConfig>({
    provider_type: 'gemini',
    api_key: '',
    api_endpoint: '',
    models: '',
    is_active: true,
  });
  const [testing, setTesting] = useState<string | null>(null);

  useEffect(() => {
    loadProviders();
  }, []);

  const loadProviders = async () => {
    try {
      const res = await listAIProviders();
      setProviders(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load AI providers');
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);

    try {
      const models = formData.models
        ? formData.models.split(',').map((m) => m.trim())
        : [];
      await configureAIProvider({
        ...formData,
        models,
      });
      setSuccess('AI provider configured successfully!');
      setShowCreate(false);
      setFormData({
        provider_type: 'gemini',
        api_key: '',
        api_endpoint: '',
        models: '',
        is_active: true,
      });
      loadProviders();
    } catch (err: any) {
      setError(err.message || 'Failed to configure AI provider');
      setLoading(false);
    }
  };

  const handleDelete = async (id: string) => {
    if (!confirm('Are you sure you want to delete this AI provider?')) return;
    try {
      await deleteAIProvider(id);
      setProviders(providers.filter((p) => p.id !== id));
    } catch (err: any) {
      setError(err.message || 'Failed to delete AI provider');
    }
  };

  const handleTest = async (id: string) => {
    setTesting(id);
    try {
      const res = await testAIProvider(id);
      alert(res.message || 'Provider test completed');
    } catch (err: any) {
      setError(err.message || 'Provider test failed');
    } finally {
      setTesting(null);
    }
  };

  const handleChange = (key: keyof AIProviderConfig, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>AI Providers</h1>
        </div>
        <div className="loading">Loading AI providers...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>AI Providers</h1>
          <p>
            Configure AI provider integrations for question generation, bulk
            marking, and practice exercises. Supported providers: Gemini,
            DeepSeek, ChatGPT, Claude.
          </p>
        </div>
        <div className="header-actions">
          <button
            className="btn btn-primary"
            onClick={() => setShowCreate(true)}
          >
            <span>+</span> Add AI Provider
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Configure AI Provider</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Provider Type</label>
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
              <div className="form-group">
                <label>API Key</label>
                <input
                  type="password"
                  name="api_key"
                  value={formData.api_key}
                  onChange={(e) => handleChange('api_key', e.target.value)}
                  placeholder="sk-..."
                  required
                />
              </div>
              <div className="form-group">
                <label>API Endpoint (optional)</label>
                <input
                  type="text"
                  name="api_endpoint"
                  value={formData.api_endpoint}
                  onChange={(e) => handleChange('api_endpoint', e.target.value)}
                  placeholder="https://api.example.com/v1"
                />
              </div>
              <div className="form-group">
                <label>Models (comma-separated)</label>
                <input
                  type="text"
                  name="models"
                  value={formData.models}
                  onChange={(e) => handleChange('models', e.target.value)}
                  placeholder="gemini-pro, gemini-pro-vision"
                />
                <p className="hint">
                  Comma-separated list of model IDs supported by this provider.
                </p>
              </div>
              <div className="form-group">
                <label>Active</label>
                <input
                  type="checkbox"
                  name="is_public"
                  checked={formData.is_public}
                  onChange={() => handleToggle('is_public')}
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary" disabled={loading}>
                {loading ? 'Configuring...' : 'Configure Provider'}
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                onClick={() => setShowCreate(false)}
              >
                Cancel
              </button>
            </div>
          </form>
        </div>
      )}

      <div className="table-container">
        <table>
          <thead>
            <tr>
              <th>Provider</th>
              <th>Type</th>
              <th>Models</th>
              <th>Status</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {providers.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No AI providers configured. Add your first provider to enable
                  AI features.
                </td>
              </tr>
            ) : (
              providers.map((p) => (
                <tr key={p.id}>
                  <td>
                    <strong>{p.name}</strong>
                  </td>
                  <td>
                    <span className={`badge badge-provider-${p.provider_type}`}>
                      {p.provider_type.toUpperCase()}
                    </span>
                  </td>
                  <td>{p.models.join(', ')}</td>
                  <td>
                    <span className={`badge ${p.is_active ? 'badge-success' : 'badge-secondary'}`}>
                      {p.is_active ? 'Active' : 'Inactive'}
                    </span>
                  </td>
                  <td className="actions">
                    <button
                      className="btn btn-sm btn-primary"
                      onClick={() => handleTest(p.id)}
                      disabled={testing === p.id}
                    >
                      {testing === p.id ? 'Testing...' : 'Test'}
                    </button>
                    <button
                      className="btn btn-sm btn-danger"
                      onClick={() => handleDelete(p.id)}
                    >
                      Delete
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
