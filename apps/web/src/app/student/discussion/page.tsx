'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import {
  listStudentDiscussionThreads,
  createDiscussionThread,
  listDiscussionPosts,
  createDiscussionPost,
  StudentDiscussionThread,
  StudentDiscussionPost,
} from "@/lib/api";

interface DiscussionThread extends StudentDiscussionThread {
  content?: string;
}

interface DiscussionPost extends StudentDiscussionPost {}

const RoleBadge = ({ role }: { role: string }) => {
  const colors: Record<string, string> = {
    student: "badge-student",
    lecturer: "badge-lecturer",
    admin: "badge-admin",
  };
  return (
    <span className={`badge ${colors[role] || "badge-default"}`}>
      {role.charAt(0).toUpperCase() + role.slice(1)}
    </span>
  );
};

export default function DiscussionPage() {
  const params = await useParams();
  const router = useRouter();
  const courseId = params.courseId as string | undefined;

  const [threads, setThreads] = useState<DiscussionThread[]>([]);
  const [currentThread, setCurrentThread] = useState<DiscussionThread | null>(null);
  const [posts, setPosts] = useState<DiscussionPost[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<'threads' | 'thread'>('threads');
  const [showCreateThread, setShowCreateThread] = useState(false);
  const [showCreatePost, setShowCreatePost] = useState(false);
  const [threadTitle, setThreadTitle] = useState('');
  const [threadContent, setThreadContent] = useState('');
  const [postContent, setPostContent] = useState('');
  const [replyingToPost, setReplyingToPost] = useState<string | null>(null);
  const [mediaFiles, setMediaFiles] = useState<File[]>([]);
  const [uploadingMedia, setUploadingMedia] = useState(false);
  const [mediaAttachments, setMediaAttachments] = useState<Array<{
    mediaType: "image" | "video" | "audio" | "document";
    url: string;
    filename: string;
    sizeBytes: number;
    durationSeconds?: number;
    thumbnailUrl?: string;
  }>>([]);

  useEffect(() => {
    loadThreads();
  }, [courseId]);

  const loadThreads = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await listStudentDiscussionThreads(courseId, 1, 50);
      setThreads(res.data);
    } catch (err: any) {
      setError(err.message || "Failed to load threads");
    } finally {
      setLoading(false);
    }
  };

  const loadPosts = async (threadId: string) => {
    setLoading(true);
    try {
      const res = await listDiscussionPosts(threadId, 1, 50);
      setPosts(res.data);
    } catch (err: any) {
      setError(err.message || "Failed to load posts");
    } finally {
      setLoading(false);
    }
  };

  const handleCreateThread = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!threadTitle.trim() || !threadContent.trim()) return;

    setLoading(true);
    try {
      if (!courseId) throw new Error("Course ID required");
      const res = await createDiscussionThread({
        courseId,
        title: threadTitle,
        content: threadContent,
        isAnonymousAllowed: false,
      });
      setThreads([res.data, ...threads]);
      setThreadTitle('');
      setThreadContent('');
      setShowCreateThread(false);
      setLoading(false);
    } catch (err: any) {
      setError(err.message || "Failed to create thread");
      setLoading(false);
    }
  };

  const handleMediaFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.files) {
      const files = Array.from(e.target.files);
      // Validate file types and sizes
      const allowedTypes = ['image/', 'video/', 'audio/', 'application/pdf'];
      const maxSize = 50 * 1024 * 1024; // 50MB
      
      for (const file of files) {
        const isAllowed = allowedTypes.some(type => file.type.startsWith(type));
        if (!isAllowed) {
          setError(`File type ${file.type} not allowed`);
          return;
        }
        if (file.size > 50 * 1024 * 1024) {
          setError(`File ${file.name} exceeds 50MB limit`);
          return;
        }
      }
      setMediaFiles(prev => [...prev, ...files]);
    }
  };

  const removeMediaFile = (index: number) => {
    setMediaFiles(prev => prev.filter((_, i) => i !== index));
  };

  const uploadMediaFiles = async (): Promise<Array<{
    mediaType: "image" | "video" | "audio" | "document";
    url: string;
    filename: string;
    sizeBytes: number;
    durationSeconds?: number;
    thumbnailUrl?: string;
  }>> => {
    if (mediaFiles.length === 0) return [];
    
    setUploadingMedia(true);
    try {
      const formData = new FormData();
      mediaFiles.forEach(file => {
        formData.append('files', file);
      });
      
      // In a real app, this would upload to a media service
      // For now, create blob URLs
      const attachments = mediaFiles.map(file => {
        let mediaType: "image" | "video" | "audio" | "document" = "document";
        if (file.type.startsWith('image/')) mediaType = "image";
        else if (file.type.startsWith('video/')) mediaType = "video";
        else if (file.type.startsWith('audio/')) mediaType = "audio";
        
        return {
          mediaType,
          url: URL.createObjectURL(file),
          filename: file.name,
          sizeBytes: file.size,
          durationSeconds: undefined,
          thumbnailUrl: mediaType === "video" ? URL.createObjectURL(file) : undefined,
        };
      });
      
      return attachments;
    } catch (err) {
      setError("Failed to process media files");
      return [];
    } finally {
      setUploadingMedia(false);
    }
  };

  const handleCreatePost = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!postContent.trim() && mediaFiles.length === 0) return;
    if (!currentThread) return;

    setLoading(true);
    try {
      // Upload media files first
      const mediaAttachments = await uploadMediaFiles();
      
      const res = await createDiscussionPost(currentThread.id, {
        content: postContent,
        parentId: replyingToPost,
        mediaAttachments,
      });
      setPosts([...posts, res.data]);
      setPostContent('');
      setMediaFiles([]);
      setMediaAttachments([]);
      setReplyingToPost(null);
      setShowCreatePost(false);
      setLoading(false);
    } catch (err: any) {
      setError(err.message || "Failed to create post");
      setLoading(false);
    }
  };

  const handleViewThread = async (thread: DiscussionThread) => {
    setCurrentThread(thread);
    setView('thread');
    await loadPosts(thread.id);
  };

  const handleReplyToPost = (postId: string) => {
    setReplyingToPost(postId);
    setShowCreatePost(true);
  };

  const formatDate = (date: string) => {
    const d = new Date(date);
    return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric', hour: '2-digit', minute: '2-digit' });
  };

  if (loading && !currentThread) {
    return (
      <div className="discussion-page">
        <div className="page-header">
          <h1>Discussion Forum</h1>
        </div>
        <div className="loading">Loading...</div>
      </div>
    );
  }

  if (error && !currentThread) {
    return (
      <div className="discussion-page">
        <div className="page-header">
          <h1>Discussion Forum</h1>
        </div>
        <div className="alert alert-error">{error}</div>
      </div>
    );
  }

  return (
    <div className="discussion-page">
      <div className="page-header">
        <div className="header-content">
          <div className="header-left">
            <Link href="/student/dashboard" className="back-btn">
              <span>←</span> Back to Dashboard
            </Link>
            <h1>Discussion Forum</h1>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary" onClick={() => setShowCreateThread(true)}>
              + Create Thread
            </button>
          </div>
        </div>
      </div>

      {error && <div className="alert alert-error">{error}</div>}

      <div className="discussion-content">
        {/* Threads List */}
        {view === 'threads' && (
          <div className="threads-section">
            <h2>Discussion Threads</h2>

            <div className="threads-list">
              {threads.length === 0 ? (
                <div className="empty-state">
                  <p>No discussion threads found.</p>
                  <button className="btn btn-primary" onClick={() => setShowCreateThread(true)}>
                    Create Thread
                  </button>
                </div>
              ) : (
                threads.map((thread) => (
                  <div key={thread.id} className="thread-card">
                    <div className="thread-header">
                      <h3>{thread.title}</h3>
                      <RoleBadge role={thread.authorRole} />
                    </div>
                    <div className="thread-content">
                      <p>{thread.content || "No content"}</p>
                    </div>
                    <div className="thread-meta">
                      <div className="author-info">
                        <span>{thread.authorName}</span>
                        <RoleBadge role={thread.authorRole} />
                      </div>
                      <span className="stats">
                        <span>{thread.replyCount} replies</span>
                        <span>{new Date(thread.lastPostAt || thread.createdAt).toLocaleDateString()}</span>
                      </span>
                    </div>
                    <div className="thread-actions">
                      <button className="btn btn-primary" onClick={() => handleViewThread(thread)}>
                        View Thread
                      </button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>
        )}

        {/* Thread View */}
        {view === 'thread' && currentThread && (
          <section className="thread-view">
            <div className="thread-header">
              <button className="btn btn-secondary" onClick={() => setView('threads')}>
                ← Back to Threads
              </button>
              <h2>{currentThread.title}</h2>
              <div className="thread-meta">
                <RoleBadge role={currentThread.authorRole} />
                <span className="author-name">{currentThread.authorName}</span>
                <span className="post-time">{new Date(currentThread.createdAt).toLocaleString()}</span>
              </div>
            </div>

            <div className="thread-content-area">
              <div className="thread-content-body">
                {currentThread.content || "No content"}
              </div>
            </div>

            <div className="posts-section">
              <h3>Posts ({posts.length})</h3>
              <div className="posts-list">
                {posts.length === 0 ? (
                  <div className="empty-posts">
                    <p>No posts yet. Be the first to reply!</p>
                    <button className="btn btn-primary" onClick={() => setShowCreatePost(true)}>
                      Be the First to Reply
                    </button>
                  </div>
                ) : (
                  posts.map((post) => (
                    <div key={post.id} className="post-card">
                      <div className="post-header">
                        <RoleBadge role={post.authorRole} />
                        <span className="author-name">{post.authorName}</span>
                        <span className="post-time">{new Date(post.createdAt).toLocaleString()}</span>
                      </div>
                      <div className="post-content">
                        {post.content}
                      </div>
                      <div className="post-actions">
                        <button 
                          className="btn btn-sm btn-secondary" 
                          onClick={() => handleReplyToPost(post.id)}
                        >
                          Reply
                        </button>
                      </div>
                    </div>
                  ))
                )}
              </div>

              <div className="create-post-section">
                <h3>{replyingToPost ? "Reply to Post" : "Add Your Reply"}</h3>
                <form onSubmit={handleCreatePost} className="create-post-form">
                  <div className="media-upload-section">
                    <label>
                      <input
                        type="file"
                        multiple
                        accept="image/*,video/*,audio/*,application/pdf"
                        onChange={handleMediaFileChange}
                        disabled={uploadingMedia}
                      />
                      <span className="media-upload-label">
                        📎 Attach media (images, video, audio, PDF - max 50MB each)
                      </span>
                    </label>
                    {mediaFiles.length > 0 && (
                      <div className="media-preview">
                        {mediaFiles.map((file, index) => (
                          <div key={index} className="media-preview-item">
                            <span>{file.name} ({Math.round(file.size / 1024)} KB)</span>
                            <button
                              type="button"
                              onClick={() => removeMediaFile(index)}
                              className="btn btn-sm btn-danger"
                            >
                              ×
                            </button>
                          </div>
                        ))}
                      </div>
                    )}
                    {uploadingMedia && <div className="upload-progress">Processing media...</div>}
                  </div>

                  <textarea
                    value={postContent}
                    onChange={(e) => setPostContent(e.target.value)}
                    rows={4}
                    placeholder={replyingToPost ? "Write your reply..." : "Write your reply..."}
                  />
                  <div className="form-actions">
                    <button type="button" className="btn btn-secondary" onClick={() => { setShowCreatePost(false); setReplyingToPost(null); setMediaFiles([]); }}>
                      Cancel
                    </button>
                    <button type="submit" className="btn btn-primary" disabled={(!postContent.trim() && mediaFiles.length === 0) || loading || uploadingMedia}>
                      {loading || uploadingMedia ? "Posting..." : "Post Reply"}
                    </button>
                  </div>
                </form>
              </div>
            </div>
          </section>
        )}
      </div>

      {/* Create Thread Modal */}
      {showCreateThread && (
        <div className="modal-overlay" onClick={() => setShowCreateThread(false)}>
          <div className="modal-card" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h2>Create New Thread</h2>
              <button className="modal-close" onClick={() => setShowCreateThread(false)}>×</button>
            </div>
            <form onSubmit={handleCreateThread} className="create-form">
              <div className="form-group">
                <label>Title</label>
                <input
                  type="text"
                  value={threadTitle}
                  onChange={(e) => setThreadTitle(e.target.value)}
                  placeholder="Enter thread title"
                  required
                />
              </div>
              <div className="form-group">
                <label>Content</label>
                <textarea
                  value={threadContent}
                  onChange={(e) => setThreadContent(e.target.value)}
                  rows={4}
                  placeholder="Enter thread content"
                  required
                />
              </div>
              <div className="form-actions">
                <button type="submit" className="btn btn-primary" disabled={loading}>
                  {loading ? "Creating..." : "Create Thread"}
                </button>
                <button type="button" className="btn btn-secondary" onClick={() => setShowCreateThread(false)}>
                  Cancel
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* Create Post Modal */}
      {showCreatePost && (
        <div className="modal-overlay" onClick={() => { setShowCreatePost(false); setReplyingToPost(null); }}>
          <div className="modal-card" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h2>{replyingToPost ? "Reply to Post" : "Add Your Reply"}</h2>
              <button className="modal-close" onClick={() => { setShowCreatePost(false); setReplyingToPost(null); }}>×</button>
            </div>
            <form onSubmit={handleCreatePost} className="create-form">
              <div className="form-group">
                <label>{replyingToPost ? "Reply" : "Reply"}</label>
                <textarea
                  value={postContent}
                  onChange={(e) => setPostContent(e.target.value)}
                  rows={4}
                  placeholder="Write your reply..."
                  required
                />
              </div>
              <div className="form-actions">
                <button type="submit" className="btn btn-primary" disabled={loading || !postContent.trim()}>
                  {loading ? "Posting..." : "Post Reply"}
                </button>
                <button type="button" className="btn btn-secondary" onClick={() => { setShowCreatePost(false); setReplyingToPost(null); }}>
                  Cancel
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}