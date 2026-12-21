'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface DiscussionThread {
  id: string;
  title: string;
  content: string;
  courseId: string;
  courseName: string;
  authorId: string;
  authorName: string;
  authorRole: 'student' | 'lecturer' | 'admin';
  replyCount: number;
  lastReplyAt?: string;
  createdAt: Date;
  isLocked: boolean;
}

interface DiscussionPost {
  id: string;
  threadId: string;
  authorId: string;
  authorName: string;
  authorRole: 'student' | 'lecturer' | 'admin';
  content: string;
  createdAt: Date;
  isEdited: boolean;
}

export default function DiscussionPage() {
  const [threads, setDiscussionThreads] = useState<DiscussionThread[]>([]);
  const [currentThread, setCurrentThread] = useState<DiscussionThread | null>(null);
  const [posts, setPosts] = useState<DiscussionPost[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  
  // Create thread state
  const [showCreateThread, setShowCreateThread] = useState(false);
  const [threadTitle, setThreadTitle] = useState('');
  const [threadContent, setThreadContent] = useState('');
  
  // Create post state
  const [showCreatePost, setShowCreatePost] = useState(false);
  const [postContent, setPostContent] = useState('');

  useEffect(() => {
    loadThreads();
  }, []);

  const loadThreads = async () => {
    setLoading(true);
    try {
      const mockThreads: DiscussionThread[] = [
        {
          id: 'thread-1',
          title: 'Question about Assignment 3',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          authorId: 'student-2',
          authorName: 'Alice Johnson',
          authorRole: 'student',
          replyCount: 5,
          lastReplyAt: new Date(Date.now() - 3600000),
          createdAt: new Date(Date.now() - 86400000 * 2),
          isLocked: false,
        },
        {
          id: 'thread-2',
          title: 'Project proposal feedback needed',
          courseId: 'course-2',
          courseName: 'Data Structures and Algorithms',
          authorId: 'student-1',
          authorName: 'Current Student',
          authorRole: 'student',
          replyCount: 2,
          lastReplyAt: new Date(Date.now() - 7200000),
          createdAt: new Date(Date.now() - 86400000),
          discussionId: 'discussion-2',
          lastActivity: new Date(Date.now() - 7200000),
        },
        {
          id: 'thread-3',
          title: 'Quiz 3 results available',
          courseId: 'course-1',
          courseName: 'Introduction to Computer Science',
          authorId: 'lecturer-1',
          authorName: 'Dr. Sarah Martinez',
          authorRole: 'lecturer',
          replyCount: 12,
          lastReplyAt: new Date(Date.now() - 1800000),
          createdAt: new Date(Date.now() - 86400000 * 3),
          discussionId: 'discussion-3',
          lastActivity: new Date(Date.now() - 1800000),
        },
      ];
      setDiscussionThreads(mockThreads);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load threads');
    } finally {
      setLoading(false);
    }
  };

  const handleCreateThread = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!threadTitle.trim() || !threadContent.trim()) return;
    
    setLoading(true);
    try {
      setLoading(true);
      await new Promise(resolve => setTimeout(resolve, 1000));
      
      const newThread: DiscussionThread = {
        id: `thread-${Date.now()}`,
        title: threadTitle,
        content: threadContent,
        courseId: 'course-1',
        courseName: 'Introduction to Computer Science',
        authorId: 'student-1',
        authorName: 'Current Student',
        authorRole: 'student',
        replyCount: 0,
        lastReplyAt: new Date(),
        createdAt: new Date(),
        discussionId: `discussion-${Date.now()}`,
        lastActivity: new Date(),
        isLocked: false,
      };
      
      setDiscussionThreads([newThread, ...discussionThreads]);
      setThreadTitle('');
      setThreadContent('');
      setShowCreateThread(false);
      setLoading(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create thread');
    } finally {
      setLoading(false);
    }
  };

  const handleCreatePost = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!postContent.trim() || !currentThread) return;
    
    setLoading(true);
    try {
      setLoading(true);
      await new Promise(resolve => setTimeout(resolve, 500));
      
      const newPost: DiscussionPost = {
        id: `post-${Date.now()}`,
        threadId: currentThread.id,
        authorId: 'student-1',
        authorName: 'Current Student',
        authorRole: 'student',
        content: postContent,
        createdAt: new Date(),
        isEdited: false,
      };
      
      setPosts([...posts, newPost]);
      setPostContent('');
      setShowCreatePost(false);
      setLoading(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create post');
    } finally {
      setLoading(false);
    }
  };

  const handleViewThread = (thread: DiscussionThread) => {
    setCurrentThread(thread);
    setPosts([
      {
        id: 'post-1',
        threadId: thread.id,
        authorId: thread.authorId,
        authorName: thread.authorName,
        authorRole: thread.authorRole,
        content: thread.content,
        createdAt: thread.createdAt,
        isEdited: false,
      },
      ...(thread.replyCount > 0 ? [
        {
          id: 'post-reply-1',
          threadId: thread.id,
          authorId: 'student-2',
          authorName: 'Another Student',
          authorRole: 'student',
          content: "Thanks for starting this thread! I had the same question.",
          createdAt: new Date(Date.now() - 3600000),
          isEdited: false,
        },
        {
          id: 'post-2',
          threadId: thread.id,
          authorId: 'lecturer-1',
          authorName: 'Dr. Sarah Martinez',
          authorRole: 'lecturer',
          content: "Great question everyone! I'll post the answer here soon.",
          createdAt: new Date(Date.now() - 1800000),
          isEdited: false,
        },
      ] : [])
    });
  };

  const formatDate = (date: Date | string) => {
    const d = new Date(date);
    return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
  };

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

      <div className="discussion-content">
        {/* Threads List */}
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
                    <span className={`badge ${thread.authorRole === 'student' ? 'badge-student' : 'badge-lecturer'}`}>
                      {thread.authorRole}
                    </span>
                  </div>
                  <div className="thread-content">
                    <p>{thread.content}</p>
                  </div>
                  <div className="thread-meta">
                    <div className="author-info">
                      <span>{thread.authorName}</span>
                      <span className="author-role">{thread.authorRole}</span>
                    </span>
                    <span className="stats">
                      <span>{thread.replyCount} replies</span>
                      <span>{new Date(thread.lastActivity || thread.created_at).toLocaleDateString()}</span>
                    </span>
                  </div>
                  <div className="thread-actions">
                    <button className="btn btn-primary" onClick={() => handleViewThread(thread)}>
                      View Thread
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}

        {/* Thread View */}
        {view === 'thread' && currentThread && (
          <section className="thread-view">
            <div className="thread-header">
              <button className="btn btn-secondary" onClick={() => setViewMode('threads')}>
                ← Back to Threads
              </button>
              <h2>{currentThread.title}</h2>
              <div className="thread-meta">
                <span className={`badge ${currentThread.authorRole === 'student' ? 'badge-student' : 'badge-lecturer'}`}>
                  {currentThread.authorRole}
                </span>
                <span className="author-name">{currentThread.authorName}</span>
                <span className="post-time">{formatDate(currentThread.createdAt)}</span>
              </div>
            </div>
            
            <div className="thread-content-area">
              <div className="thread-content-body">
                {currentThread.content}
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
                        <span className={`badge ${post.authorRole === 'student' ? 'badge-student' : 'badge-lecturer'}`}>
                          {post.authorRole}
                        </span>
                        <span className="author-name">{post.authorName}</span>
                        <span className="post-time">{formatDate(post.createdAt)}</span>
                      </div>
                      <div className="post-content">
                        {post.content}
                      </div>
                    </div>
                  ))}
                )}
              </div>
              
              <div className="create-post-section">
                <h3>Add Your Reply</h3>
                <form onSubmit={handleCreatePost}>
                  <textarea
                    value={postContent}
                    onChange={(e) => setPostContent(e.target.value)}
                    rows={4}
                    placeholder="Write your reply here..."
                  />
                  <div className="form-actions">
                    <button className="btn btn-secondary" onClick={() => setShowCreatePost(false)}>
                      Cancel
                    </button>
                    <button className="btn btn-primary" type="submit" disabled={!postContent.trim()}>
                      Post Reply
                    </button>
                  </div>
                </form>
              </div>
            </div>
          </section>
        )}
      </div>
    </div>
  );
}

function formatDate(date: Date | string) {
  const d = new Date(date);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}