-- Discussion Forum Tables
-- Migration: 20240102000002_discussion_forum

CREATE TYPE discussion_status AS ENUM (
    'open',
    'locked',
    'archived',
    'resolved'
);

CREATE TYPE reaction_type AS ENUM (
    'like',
    'helpful',
    'insightful',
    'confused',
    'disagree'
);

-- Discussion Threads
CREATE TABLE discussion_threads (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    course_id UUID NOT NULL REFERENCES courses(id) ON DELETE CASCADE,
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title VARCHAR(500) NOT NULL,
    content TEXT NOT NULL,
    is_pinned BOOLEAN NOT NULL DEFAULT FALSE,
    is_locked BOOLEAN NOT NULL DEFAULT FALSE,
    is_anonymous_allowed BOOLEAN NOT NULL DEFAULT FALSE,
    view_count BIGINT NOT NULL DEFAULT 0,
    reply_count BIGINT NOT NULL DEFAULT 0,
    last_post_at TIMESTAMPTZ,
    last_post_by UUID REFERENCES users(id) ON DELETE SET NULL,
    status discussion_status NOT NULL DEFAULT 'open',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_threads_course ON discussion_threads(course_id);
CREATE INDEX idx_threads_author ON discussion_threads(author_id);
CREATE INDEX idx_threads_status ON discussion_threads(status);
CREATE INDEX idx_threads_pinned ON discussion_threads(is_pinned) WHERE is_pinned = TRUE;
CREATE INDEX idx_threads_last_post ON discussion_threads(last_post_at DESC);

-- Discussion Posts
CREATE TABLE discussion_posts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    thread_id UUID NOT NULL REFERENCES discussion_threads(id) ON DELETE CASCADE,
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    parent_id UUID REFERENCES discussion_posts(id) ON DELETE CASCADE,
    is_solution BOOLEAN NOT NULL DEFAULT FALSE,
    is_edited BOOLEAN NOT NULL DEFAULT FALSE,
    edited_at TIMESTAMPTZ,
    like_count BIGINT NOT NULL DEFAULT 0,
    reply_count BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_posts_thread ON discussion_posts(thread_id);
CREATE INDEX idx_posts_author ON discussion_posts(author_id);
CREATE INDEX idx_posts_parent ON discussion_posts(parent_id);
CREATE INDEX idx_posts_solution ON discussion_posts(is_solution) WHERE is_solution = TRUE;
CREATE INDEX idx_posts_created ON discussion_posts(created_at);

-- Discussion Reactions
CREATE TABLE discussion_reactions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    post_id UUID NOT NULL REFERENCES discussion_posts(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reaction_type reaction_type NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_reactions_post ON discussion_reactions(post_id);
CREATE INDEX idx_reactions_user ON discussion_reactions(user_id);
CREATE UNIQUE INDEX idx_reactions_unique ON discussion_reactions(post_id, user_id);

-- Thread Subscriptions
CREATE TABLE thread_subscriptions (
    thread_id UUID NOT NULL REFERENCES discussion_threads(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    subscribed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (thread_id, user_id)
);

-- Updated at triggers
CREATE TRIGGER update_discussion_threads_updated_at BEFORE UPDATE ON discussion_threads FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
CREATE TRIGGER update_discussion_posts_updated_at BEFORE UPDATE ON discussion_posts FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();