'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';

interface DiscussionThread {
  id: string;
  title: string;
  content: string;
  courseId: string;
  courseName: string;
  authorId: EntityId;
  authorName: string;
  authorRole: UserRole;
  replyCount: number;
  lastReplyAt?: Date;
  createdAt: Date;
  discussionId: EntityId;
}

interface DiscussionPost {
  id: string;
  threadId: EntityId;
  authorId: EntityId;
  authorName: string;
  authorRole: UserRole;
  content: string;
  createdAt: Date;
  updatedAt?: Date;
  isEdited: boolean;
}

interface CreateThreadData {
  title: string;
  content: string;
  courseId: EntityId;
}

interface CreatePostData {
  threadId: EntityId;
  content: string;
}

export default function DiscussionPage() {
  const [threads, setDiscussionThreads] = useState<DiscussionThreadSummary[]>([]);
  const [currentThread, setCurrentThread] = useState<DiscussionThread | null>(null);
  const [posts, setPosts] = useState<DiscussionPost[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<'threads' | 'thread'>('threads');
  
  // Create thread state
  const [showCreateThread, setShowCreateThread] = useState(false);
  const [threadTitle, setThreadTitle] = useState('');
  const [threadContent, setThreadContent] = useState('');
  
  // Create post state
  const [showCreatePost, setShowCreatePost] = useState(false);
  const [postContent, setPostContent] = useState('');
  
  // Mock data - in production, this comes from API
  const [mockThreads, setMockThreads] = useState<DiscussionThreadSummary[]>([
    {
      id: 'thread-1',
      title: 'Question about Assignment 3',
      courseId: 'course-1',
      courseName: 'Introduction to Computer Science',
      authorId: 'student-2',
      authorName: 'Alice Johnson',
      authorRole: UserRole.STUDENT,
      replyCount: 5,
      lastReplyAt: new Date(Date.now() - 3600000),
      createdAt: new Date(Date.now() - 86400000 * 2),
      discussionId: 'discussion-1',
      lastActivity: new Date(Date.now() - 3600000),
    },
    {
      id: 'thread-2',
      title: 'Project proposal feedback needed',
      courseId: 'course-2',
      courseName: 'Data Structures and Algorithms',
      authorId: 'student-1',
      authorName: 'Current Student',
      authorRole: UserRole.STUDENT,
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
      authorRole: UserRole.LECTURER,
      replyCount: 12,
      lastReplyAt: new Date(Date.now() - 1800000),
      createdAt: new Date(Date.now() - 86400000 * 3),
      discussionId: 'discussion-3',
      lastActivity: new Date(Date.now() - 1800000),
    },
  ]);
  
  const mockPosts: DiscussionPost[] = [
    {
      id: 'post-1',
      threadId: 'thread-1',
      authorId: 'student-2',
      authorName: 'Alice Johnson',
      authorRole: UserRole.STUDENT,
      content: 'I am having trouble with the for loop in my assignment. Can anyone help me understand how to iterate over a list?',
      createdAt: new Date(Date.now() - 86400000 * 2),
      answers: [],
    },
    {
      id: 'post-2',
      threadId: 'thread-1',
      authorId: 'lecturer-1',
      authorName: 'Dr. Sarah Martinez',
      authorRole: UserRole.LECTURER,
      content: 'Remember to use for...of for arrays and for...in for objects.',
      createdAt: new Date(Date.now() - 86400000 * 1.5),
      answers: [],
    },
    {
      id: 'post-3',
      threadId: 'thread-1',
      authorId: 'student-1',
      authorName: 'Current Student',
      authorRole: UserRole.STUDENT,
      content: 'Thank you! That makes more sense now.',
      createdAt: new Date(Date.now() - 86400000 * 1),
      answers: [],
    },
  ];

  useEffect(() => {
    setDiscussionThreads(mockThreads);
    setPosts(mockPosts);
  }, []);

  const handleCreateThread = (e: React.FormEvent) => {
    e.preventDefault();
    if (!threadTitle.trim() || !threadContent.trim()) return;
    
    setLoading(true);
    setTimeout(() => {
      const newThread: DiscussionThreadSummary = {
        id: `thread-${Date.now()}`,
        title: threadTitle,
        courseId: 'course-1',
        course_name: 'Introduction to Computer Science',
        author_id: 'student-1',
        author_name: 'Current Student',
        author_role: UserRole.STUDENT,
        reply_count: 0,
        last_reply_at: new Date(),
        created_at: new Date(),
        discussion_id: `discussion-${Date.now()}`,
        last_activity: new Date(),
      };
      setDiscussionThreads([newThread, ...discussionThreads]);
      setThreadTitle('');
      setThreadContent('');
      setShowCreateThread(false);
      setLoading(false);
    }, 1000);
  };

  const handleCreatePost = (e: React.FormEvent) => {
    e.preventDefault();
    if (!postContent.trim()) return;
    
    setLoading(true);
    setTimeout(() => {
      const newPost: DiscussionPost = {
        id: `post-${Date.now()}`,
        threadId: currentThread.id,
        authorId: 'student-1',
        authorName: 'Current Student',
        authorRole: UserRole.STUDENT,
        content: postContent,
        createdAt: new Date(),
      };
      
      setPosts([...posts, newPost]);
      setPostContent('');
      setShowCreatePost(false);
      setLoading(false);
    }, 500);
  };

  const handleThreadClick = (thread: DiscussionThreadSummary) => {
    setCurrentThread(thread);
    setMode('thread');
  };

  const courseNameMap: Record<string, string> = {
    'course-1': 'Introduction to Computer Science',
    'course-2': 'Data Structures and Algorithms',
  };

  return (
    <div className="discussion-page">
      <div className="discussion-header">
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
        {/* Threads View */}
        {view === 'threads' && (
          <div className="threads-section">
            <h2>Discussion Threads</h2>
            <p className="subtitle">Discuss course materials and assignments with classmates.</p>
            
            <div className="threads-list">
              {discussionThreads.length === 0 ? (
                <div className="empty-state">
                  <p>No threads yet. Start a new discussion!</p>
                  <button className="btn btn-primary" onClick={() => setShowCreateThread(true)}>
                    Create Thread
                  </button>
                </div>
              ) : (
                discussionThreads.map((thread) => (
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
                      <span className="author">
                        <span className={`author-role ${thread.authorRole}`}>{thread.authorRole}</span>
                        <span className="author-name">{thread.authorName}</span>
                      </span>
                      <span className="course-info">
                        {courseNameMap[thread.courseId] || thread.courseName}
                      </span>
                      <span className="time">
                        {formatRelativeTime(thread.last_activity || thread.created_at)}
                      </span>
                    </div>
                    <div className="thread-actions">
                      <span className="replies">
                        {thread.reply_count} replies
                      </span>
                      <button className="btn btn-sm btn-primary" onClick={() => {
                        setCurrentThread(thread);
                        setViewMode('thread');
                      }}>
                        View Thread
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </section>
        )}

        {/* Thread View */}
        {view === 'thread' && currentThread && (
          <section className="thread-view">
            <div className="thread-header">
              <button className="back-btn" onClick={() => setViewMode('threads')}>
                ← Back to Threads
              </button>
              <h2>{currentThread.title}</h2>
              <div className="thread-meta">
                <span className={`badge ${currentThread.author_role === 'student' ? 'badge-student' : 'badge-lecturer'}`}>
                  {currentThread.author_role}
                </span>
                <span>{currentThread.author_name}</span>
                <span>{formatDate(currentThread.created_at)}</span>
              </div>
            </div>
            
            <div className="thread-content">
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
                  </div>
                ) : (
                  posts.map((post) => (
                    <div key={post.id} className="post-card">
                      <div className="post-header">
                        <div className="post-author">
                          <span className={`author-role ${post.author_role}`}>
                            {post.author_role}
                          </span>
                          <span className="author-name">{post.author_name}</span>
                        </div>
                        <span className="post-time">
                          {formatDate(post.created_at)}
                        </span>
                      </div>
                      <div className="post-content">
                        <p>{post.content}</p>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            </div>
            
            <div className="create-post-section">
              <h3>Add Your Reply</h3>
              <form onSubmit={handleCreatePost}>
                <div className="form-group">
                  <textarea
                    placeholder="Write your reply..."
                    value={postContent}
                    onChange={(e) => setPostContent(e.target.value)}
                    rows={4}
                  />
                </div>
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
          </section>
        )}
      </div>
    </div>
  );
}

function formatDate(dateString: string) {
  const d = new Date(dateString);
  return d.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
}

function formatRelativeTime(date: Date | string) {
  const d = new Date(date);
  const now = new Date();
  const diff = d.getTime() - now.getTime();
  const days = Math.ceil(diff / (1000 * 60 * 60 * 24));
  if (days === 0) return 'Today';
  if (days === 1) return 'Yesterday';
  if (days > 0 && days <= 7) return `${days} days ago`;
  return d.toLocaleDateString();
}