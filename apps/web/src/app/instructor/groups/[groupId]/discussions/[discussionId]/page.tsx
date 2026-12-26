'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import {
  getGroupDiscussion,
  listDiscussionPosts,
  createDiscussionPost,
  GroupDiscussion,
  GroupDiscussionPost,
  GroupDiscussionPostCreateData,
} from '@/lib/api';

export default function GroupDiscussionPage({
  params,
}: {
  params: { groupId: string; discussionId: string };
}) {
  const [discussion, setDiscussion] = useState<GroupDiscussion | null>(null);
  const [posts, setPosts] = useState<GroupDiscussionPost[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [content, setContent] = useState('');
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    loadDiscussion();
    loadPosts();
  }, [params.discussionId]);

  const loadDiscussion = async () => {
    try {
      const res = await getGroupDiscussion(params.discussionId);
      setDiscussion(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load discussion');
    } finally {
      setLoading(false);
    }
  };

  const loadPosts = async () => {
    try {
      const res = await listDiscussionPosts(params.discussionId);
      setPosts(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load posts');
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!content.trim()) return;
    setSubmitting(true);
    try {
      await createDiscussionPost(params.discussionId, {
        author_id: 'student-1',
        content,
      });
      setContent('');
      loadPosts();
    } catch (err: any) {
      setError(err.message || 'Failed to create post');
    } finally {
      setSubmitting(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Discussion</h1>
        </div>
        <div className="loading">Loading discussion...</div>
      </div>
    );
  }

  if (!discussion) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Discussion</h1>
        </div>
        {error && <div className="alert alert-error">{error}</div>}
        <a href="/instructor/groups" className="btn btn-primary">
          Back to Groups
        </a>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>{discussion.title}</h1>
          <p>{discussion.description || 'No description'}</p>
        </div>
        <div className="header-actions">
          <Link
            href={`/instructor/groups/${params.groupId}`}
            className="btn btn-secondary"
          >
            Back to Group
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="discussion-details">
        <div className="discussion-card">
          <div className="discussion-header">
            <h3>{discussion.title}</h3>
            <span
              className={`badge ${
                discussion.is_enabled ? 'badge-success' : 'badge-secondary'
              }`}
            >
              {discussion.is_enabled ? 'Enabled' : 'Disabled'}
            </span>
          </div>
          <div className="discussion-content">{discussion.description}</div>
          <div className="discussion-meta">
            <span className="meta-item">
              Max Replies:{' '}
              {discussion.max_replies_per_student || 'Unlimited'}
            </span>
            <span className="meta-item">
              Edit Before Deadline:{' '}
              {discussion.allow_edit_before_deadline ? 'Yes' : 'No'}
            </span>
            <span className="meta-item">
              Auto-Lock:{' '}
              {discussion.lock_after_deadline ? 'Yes' : 'No'}
            </span>
            {discussion.deadline && (
              <span className="meta-item">
                Deadline: {new Date(discussion.deadline).toLocaleDateString()}
              </span>
            )}
          </div>
        </div>
      </div>

      <section className="posts-section">
        <div className="section-header">
          <h2>Posts ({posts.length})</h2>
        </div>

        <div className="posts-list">
          {posts.length === 0 ? (
            <div className="empty-state">
              <p>No posts yet. Be the first to start the discussion!</p>
            </div>
          ) : (
            posts.map((post) => (
              <div key={post.id} className="post-card">
                <div className="post-header">
                  <span className="author-name">{post.author_id}</span>
                  <span className="post-time">
                    {new Date(post.created_at).toLocaleDateString()}
                  </span>
                  {post.is_edited && (
                    <span className="badge badge-info">Edited</span>
                  )}
                </div>
                <div className="post-content">{post.content}</div>
              </div>
            ))
          )}
        </div>

        <div className="create-post-form">
          <h3>Add Your Post</h3>
          <form onSubmit={handleSubmit} className="post-form">
            <div className="form-group">
              <textarea
                name="content"
                value={content}
                onChange={(e) => setContent(e.target.value)}
                rows={4}
                placeholder="Write your post..."
                required
              />
            </div>
            <div className="form-actions">
              <button
                type="submit"
                className="btn btn-primary"
                disabled={submitting || !content.trim()}
              >
                {submitting ? 'Posting...' : 'Post'}
              </button>
            </div>
          </form>
        </div>
      </section>
    </div>
  );
}
