"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import {
  listInstructorBlogPosts,
  createInstructorBlogPost,
  publishBlogPost,
  archiveBlogPost,
  deleteBlogPost,
  BlogPost,
  BlogPostCreateData,
} from "@/lib/api";

const StatusBadge = ({ status }: { status: string }) => {
  const colors: Record<string, string> = {
    Published: "badge-success",
    Draft: "badge-secondary",
    Archived: "badge-default",
  };
  return (
    <span className={`status-badge ${colors[status] || "badge-default"}`}>
      {status}
    </span>
  );
};

export default function InstructorBlogsPage() {
  const [posts, setPosts] = useState<BlogPost[]>([]);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);
  const [formData, setFormData] = useState<BlogPostCreateData>({
    author_id: "",
    title: "",
    slug: "",
    content: "",
    excerpt: "",
    featured_image: "",
    status: "Draft",
  });

  useEffect(() => {
    loadPosts();
  }, []);

  const loadPosts = async () => {
    try {
      const res = await listInstructorBlogPosts(1, 50);
      setPosts(res.data);
      setError(null);
    } catch (err: any) {
      setError(err.message || "Failed to load posts");
    } finally {
      setLoading(false);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      await createInstructorBlogPost(formData);
      setSuccess("Blog post created successfully!");
      setShowCreate(false);
      setFormData({
        author_id: "",
        title: "",
        slug: "",
        content: "",
        excerpt: "",
        featured_image: "",
        status: "Draft",
      });
      loadPosts();
    } catch (err: any) {
      setError(err.message || "Failed to create post");
    } finally {
      setLoading(false);
    }
  };

  const handleUpdate = async (id: string, data: BlogPostCreateData) => {
    setLoading(true);
    setError(null);
    try {
      await updateBlogPost(id, data);
      setSuccess("Blog post updated successfully!");
      setEditingId(null);
      loadPosts();
    } catch (err: any) {
      setError(err.message || "Failed to update post");
    } finally {
      setLoading(false);
    }
  };

  const handlePublish = async (id: string) => {
    try {
      await publishBlogPost(id);
      setPosts(posts.map((p) => (p.id === id ? { ...p, status: "Published" } : p)));
      setSuccess("Post published!");
    } catch (err: any) {
      setError(err.message || "Failed to publish");
    }
  };

  const handleArchive = async (id: string) => {
    try {
      await archiveBlogPost(id);
      setPosts(posts.map((p) => (p.id === id ? { ...p, status: "Archived" } : p)));
      setSuccess("Post archived!");
    } catch (err: any) {
      setError(err.message || "Failed to archive");
    }
  };

  const handleDelete = async (id: string) => {
    if (!confirm("Are you sure you want to delete this post?")) return;
    try {
      await deleteBlogPost(id);
      setPosts(posts.filter((p) => p.id !== id));
      setSuccess("Post deleted!");
    } catch (err: any) {
      setError(err.message || "Failed to delete");
    }
  };

  const handleChange = (key: keyof BlogPostCreateData, value: string) => {
    setFormData({ ...formData, [key]: value });
  };

  const generateSlug = (title: string) => {
    return title
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/(^-|-$)/g, "");
  };

  const handleTitleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const title = e.target.value;
    handleChange("title", title);
    if (!formData.slug || formData.slug === generateSlug(formData.title)) {
      handleChange("slug", generateSlug(title));
    }
  };

  const startEdit = (post: BlogPost) => {
    setEditingId(post.id);
    setFormData({
      author_id: post.author_id,
      title: post.title,
      slug: post.slug,
      content: post.content,
      excerpt: post.excerpt || "",
      featured_image: post.featured_image || "",
      status: post.status,
    });
  };

  if (loading && !showCreate && !editingId) {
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
          <h1>My Blog Posts</h1>
          <p>Create and manage your blog articles. Share knowledge with students and the community.</p>
        </div>
        <div className="header-actions">
          <button className="btn btn-primary" onClick={() => { setShowCreate(true); setEditingId(null); }}>
            <span>+</span> Create Post
          </button>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}
      {success && <div className="alert alert-success">{success}</div>}

      {(showCreate || editingId) && (
        <div className="create-card">
          <h2>{editingId ? "Edit Blog Post" : "Create New Blog Post"}</h2>
          <form onSubmit={editingId ? (e) => handleUpdate(editingId, formData) : handleSubmit} className="create-form">
            <div className="form-grid">
              <div className="form-group">
                <label>Author ID (your ID)</label>
                <input
                  type="text"
                  name="author_id"
                  value={formData.author_id}
                  onChange={(e) => handleChange("author_id", e.target.value)}
                  required
                  placeholder="Your instructor ID"
                />
              </div>
              <div className="form-group">
                <label>Title</label>
                <input
                  type="text"
                  name="title"
                  value={formData.title}
                  onChange={handleTitleChange}
                  placeholder="e.g. Tips for Better Study Habits"
                  required
                />
              </div>
              <div className="form-group">
                <label>Slug (URL-friendly)</label>
                <input
                  type="text"
                  name="slug"
                  value={formData.slug}
                  onChange={(e) => handleChange("slug", e.target.value)}
                  placeholder="e.g. tips-for-better-study-habits"
                  required
                />
                <small className="text-gray-500">Auto-generated from title</small>
              </div>
              <div className="form-group full-width">
                <label>Content</label>
                <textarea
                  name="content"
                  value={formData.content}
                  onChange={(e) => handleChange("content", e.target.value)}
                  rows={10}
                  placeholder="Write your article content here..."
                  required
                />
              </div>
              <div className="form-group full-width">
                <label>Excerpt (for listings)</label>
                <textarea
                  name="excerpt"
                  value={formData.excerpt}
                  onChange={(e) => handleChange("excerpt", e.target.value)}
                  rows={3}
                  placeholder="Short summary shown in blog listings..."
                />
              </div>
              <div className="form-group">
                <label>Featured Image URL</label>
                <input
                  type="text"
                  name="featured_image"
                  value={formData.featured_image}
                  onChange={(e) => handleChange("featured_image", e.target.value)}
                  placeholder="https://example.com/image.jpg"
                />
              </div>
              <div className="form-group">
                <label>Status</label>
                <select
                  name="status"
                  value={formData.status || "Draft"}
                  onChange={(e) => handleChange("status", e.target.value as any)}
                >
                  <option value="Draft">Draft</option>
                  <option value="Published">Published</option>
                  <option value="Archived">Archived</option>
                </select>
              </div>
            </div>
            <div className="form-actions">
              <button type="submit" className="btn btn-primary" disabled={loading}>
                {loading ? "Saving..." : editingId ? "Update Post" : "Create Post"}
              </button>
              <button type="button" className="btn btn-secondary" onClick={() => { setShowCreate(false); setEditingId(null); }}>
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
              <th>Created</th>
              <th>Actions</th>
            </tr>
          </thead>
          <tbody>
            {posts.length === 0 ? (
              <tr>
                <td colSpan={5} className="empty">
                  No blog posts yet. <button className="btn btn-sm btn-primary" onClick={() => setShowCreate(true)}>Create your first post</button>
                </td>
              </tr>
            ) : (
              posts.map((post) => (
                <tr key={post.id}>
                  <td>
                    <strong>{post.title}</strong>
                    {post.excerpt && <p className="text-sm text-gray-500 mt-1 line-clamp-1">{post.excerpt}</p>}
                  </td>
                  <td><code>{post.slug}</code></td>
                  <td><StatusBadge status={post.status} /></td>
                  <td>{new Date(post.created_at).toLocaleDateString()}</td>
                  <td className="actions">
                    {editingId === post.id ? (
                      <>
                        <button className="btn btn-sm btn-primary" onClick={() => handleUpdate(post.id, formData)}>Save</button>
                        <button className="btn btn-sm btn-secondary" onClick={() => setEditingId(null)}>Cancel</button>
                      </>
                    ) : (
                      <>
                        <button className="btn btn-sm btn-secondary" onClick={() => startEdit(post)}>Edit</button>
                        {post.status === "Draft" && (
                          <button className="btn btn-sm btn-primary" onClick={() => handlePublish(post.id)}>Publish</button>
                        )}
                        {post.status === "Published" && (
                          <button className="btn btn-sm btn-secondary" onClick={() => handleArchive(post.id)}>Archive</button>
                        )}
                        <button className="btn btn-sm btn-danger" onClick={() => handleDelete(post.id)}>Delete</button>
                      </>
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