'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { getBlogPost } from '@/lib/api';

export default function BlogDetailPage({
  params,
}: {
  params: { blogId: string };
}) {
  const [post, setPost] = useState<any>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadPost();
  }, [params.blogId]);

  const loadPost = async () => {
    try {
      const res = await getBlogPost(params.blogId);
      setPost(res.data);
    } catch (err: any) {
      setError(err.message || 'Failed to load post');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Blog Post</h1>
        </div>
        <div className="loading">Loading post...</div>
      </div>
    );
  }

  if (!post) {
    return (
      <div className="instructor-page">
        <div className="page-header">
          <h1>Blog Post</h1>
        </div>
        {error && <div className="alert alert-error">{error}</div>}
        <a href="/admin/blogs" className="btn btn-primary">
          Back to Posts
        </a>
      </div>
    );
  }

  return (
    <div className="instructor-page">
      <div className="page-header">
        <div className="header-content">
          <h1>{post.title}</h1>
          <p>{post.excerpt || 'No excerpt'}</p>
        </div>
        <div className="header-actions">
          <Link href="/admin/blogs" className="btn btn-secondary">
            Back to Posts
          </Link>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="blog-detail">
        <div className="post-meta">
          <span className="author">Author: {post.author_id}</span>
          <span className="status">
            {post.status}
          </span>
          <span className="date">
            {new Date(post.created_at).toLocaleDateString()}
          </span>
        </div>

        <div className="post-content" dangerouslySetInnerHTML={{ __html: post.content }} />
      </div>
    </div>
  );
}
