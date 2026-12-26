'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  listBlogPosts,
  createBlogPost,
  BlogPost,
  BlogPostCreateData,
  BlogPostStatus,
} from '@/lib/api';

export default function BlogsPage() {
  const [posts, setPosts] = useState<BlogPost[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadPosts();
  }, []);

  const loadPosts = async () => {
    try {
      const res = await listBlogPosts(1, 50);
      setPosts(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || 'Failed to load posts');
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      await createBlogPost(formData);
      setSuccess('Blog post created successfully!');
      setShowCreate(false);
      setFormData({
        author_id: '',
        title: '',
        slug: '',
        content: '',
        excerpt: '',
        featured_image: '',
      });
      loadPosts();
    } catch (err: any) {
      setError(err.message || 'Failed to create post');
      setLoading(false);
    }
  };

  const handleChange = (key: keyof BlogPostCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const handlePublish = (id: string) => {
    // In a full implementation, this would call publish API
    setPosts(
      posts.map((p) =>
        p.id === id
          ? { ...p, status: BlogPostStatus.Published as any }
          : p
      )
    );
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Blog Posts</h1>
        </div>
        <div className="loading">Loading posts...</div>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>Blog Posts</h1>
          <p>
            Create and manage institutional blog posts. Share news, updates,
            and announcements with your community.
          </p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => setShowCreate(true)}>
            <span>+</span> Create Post
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {showCreate && (
        <div className="create-card">
          <h2>Create New Blog Post</h2>
          <form onSubmit={handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Author ID</label>
                <input
                  type="text"
                  name="author_id"
                  value={formData.author_id}
                  onChange={(e) => handleChange('author_id', e.target.value)}
                  required
                />
              </div>
              <div className="form-group">
                <label>Title</label>
                <input
                  type="text"
                  name="title"
                  value={formData.title}
                  onChange={(e) => handleChange('title', e.target.value)}
                  placeholder="e.g. Welcome to Our College"
                  required
                />
              </div>
              <div className="form-group">
                <label>Slug (URL-friendly)</label>
                <input
                  type="text"
                  name="slug"
                  value={formData.slug}
                  onChange={(e) => handleChange('slug', e.target.value)}
                  placeholder="e.g. welcome-to-our-college"
                  required
                />
              </div>
              <div className="form-group">
                <label>Content</label>
                <textarea
                  name="content"
                  value={formData.content}
                  onChange={(e) => handleChange('content', e.target.value)}
                  rows={8}
                  placeholder="Write your blog post content..."
                  required
                />
              </div>
              <div className="form-group">
                <label>Excerpt</label>
                <input
                  type="text"
                  name="excerpt"
                  value={formData.excerpt}
                  onChange={(e) => handleChange('excerpt', e.target.value)}
                  placeholder="Short excerpt for listings"
                />
              </div>
              <div className="form-group">
                <label>Featured Image URL</label>
                <input
                  type="text"
                  name="featured_image"
                  value={formData.featured_image}
                  onChange={(e) => handleChange('featured_image', e.target.value)}
                  placeholder="https://example.com/image.jpg"
                />
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary" disabled={loading}>
                {loading ? 'Creating...' : 'Create Post'}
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
              <th>Title</th>
              <th>Slug</th>
              <th>Status</th>
              <th>Author</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {posts.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No blog posts found. Create your first post.
                </td>
              </tr>
            ) : (
              posts.map((post) => (
                <tr key={post.id}>
                  <td>{post.title}</td>
                  <td>{post.slug}</td>
                  <td>
                    <span
                      className={`badge ${
                        post.status === 'Published'
                          ? 'badge-success'
                          : 'badge-secondary'
                      }`}
                    >
                      {post.status}
                    </span>
                  </td>
                  <td>{post.author_id}</td>
                  <td className="actions">
                    <Link
                      href={`/admin/blogs/${post.id}`}
                      className="btn btn-sm btn-primary"
                    >
                      View
                    </Link>
                    <button className="btn btn-sm btn-primary">
                      {post.status === 'Published' ? 'Archive' : 'Publish'}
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
