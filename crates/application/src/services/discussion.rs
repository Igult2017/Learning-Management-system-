//! Discussion Forum Services

use crate::common::{
    CreatePostCommand, CreateThreadCommand, DiscussionPost, DiscussionReaction, DiscussionStatus,
    DiscussionThread, PaginatedResult, PostFilters, PostListParams, PostSearchParams, PostSort,
    ReactionType, ThreadFilters, ThreadListParams, ThreadSearchParams, ThreadSort,
    UpdatePostCommand, UpdateThreadCommand,
};
use crate::ports::DiscussionRepository;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use std::sync::Arc;

/// Discussion Forum Service
#[async_trait]
pub trait DiscussionService: Send + Sync {
    // Thread operations
    async fn create_thread(&self, cmd: CreateThreadCommand) -> DomainResult<DiscussionThread>;
    async fn get_thread(&self, id: EntityId) -> DomainResult<DiscussionThread>;
    async fn update_thread(
        &self,
        id: EntityId,
        cmd: UpdateThreadCommand,
    ) -> DomainResult<DiscussionThread>;
    async fn delete_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn list_threads(
        &self,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn pin_thread(&self, id: EntityId) -> DomainResult<DiscussionThread>;
    async fn unpin_thread(&self, id: EntityId) -> DomainResult<DiscussionThread>;
    async fn lock_thread(&self, id: EntityId) -> DomainResult<DiscussionThread>;
    async fn unlock_thread(&self, id: EntityId) -> DomainResult<DiscussionThread>;
    async fn resolve_thread(&self, id: EntityId) -> DomainResult<DiscussionThread>;
    async fn get_course_threads(
        &self,
        course_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn get_student_threads(
        &self,
        student_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;

    // Post operations
    async fn create_post(&self, cmd: CreatePostCommand) -> DomainResult<DiscussionPost>;
    async fn get_post(&self, id: EntityId) -> DomainResult<DiscussionPost>;
    async fn update_post(
        &self,
        id: EntityId,
        cmd: UpdatePostCommand,
    ) -> DomainResult<DiscussionPost>;
    async fn delete_post(&self, id: EntityId) -> DomainResult<()>;
    async fn list_thread_posts(
        &self,
        thread_id: EntityId,
        params: PostListParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>>;
    async fn mark_as_solution(
        &self,
        post_id: EntityId,
        author_id: EntityId,
    ) -> DomainResult<DiscussionPost>;
    async fn like_post(
        &self,
        post_id: EntityId,
        user_id: EntityId,
        reaction: ReactionType,
    ) -> DomainResult<DiscussionReaction>;
    async fn unlike_post(&self, post_id: EntityId, user_id: EntityId) -> DomainResult<()>;
    async fn get_post_reactions(&self, post_id: EntityId) -> DomainResult<Vec<DiscussionReaction>>;

    // Thread subscriptions
    async fn subscribe_to_thread(&self, thread_id: EntityId, user_id: EntityId)
        -> DomainResult<()>;
    async fn unsubscribe_from_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()>;
    async fn get_thread_subscribers(&self, thread_id: EntityId) -> DomainResult<Vec<EntityId>>;

    // Search
    async fn search_threads(
        &self,
        params: ThreadSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn search_posts(
        &self,
        params: PostSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>>;
}

/// Discussion Forum Service Implementation
pub struct DiscussionServiceImpl {
    repo: Arc<dyn DiscussionRepository>,
}

impl DiscussionServiceImpl {
    pub fn new(repo: Arc<dyn DiscussionRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl DiscussionService for DiscussionServiceImpl {
    async fn create_thread(&self, cmd: CreateThreadCommand) -> DomainResult<DiscussionThread> {
        let thread = DiscussionThread {
            id: EntityId::new(),
            course_id: cmd.course_id,
            author_id: cmd.author_id,
            title: cmd.title,
            content: cmd.content,
            is_pinned: false,
            is_locked: false,
            is_resolved: false,
            is_anonymous_allowed: cmd.is_anonymous_allowed,
            view_count: 0,
            reply_count: 0,
            last_post_at: None,
            last_post_by: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            version: 1,
        };

        self.repo.create_thread(&thread).await?;
        Ok(thread)
    }

    async fn get_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        self.repo
            .get_thread(id)
            .await?
            .ok_or(DomainError::NotFound("Thread not found".into()))
    }

    async fn update_thread(
        &self,
        id: EntityId,
        cmd: UpdateThreadCommand,
    ) -> DomainResult<DiscussionThread> {
        let mut thread = self.get_thread(id).await?;

        if let Some(title) = cmd.title {
            thread.title = title;
        }
        if let Some(content) = cmd.content {
            thread.content = Some(content);
        }
        if let Some(is_pinned) = cmd.is_pinned {
            thread.is_pinned = is_pinned;
        }
        if let Some(is_anonymous_allowed) = cmd.is_anonymous_allowed {
            thread.is_anonymous_allowed = is_anonymous_allowed;
        }

        thread.updated_at = chrono::Utc::now();
        self.repo.update_thread(&thread).await?;
        Ok(thread)
    }

    async fn delete_thread(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete_thread(id).await
    }

    async fn list_threads(
        &self,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        self.repo.list_threads(params).await
    }

    async fn pin_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        self.repo.pin_thread(id).await?;
        self.get_thread(id).await
    }

    async fn unpin_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        self.repo.unpin_thread(id).await?;
        self.get_thread(id).await
    }

    async fn lock_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        self.repo.lock_thread(id).await?;
        self.get_thread(id).await
    }

    async fn unlock_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        self.repo.unlock_thread(id).await?;
        self.get_thread(id).await
    }

    async fn resolve_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        self.repo.resolve_thread(id).await?;
        self.get_thread(id).await
    }

    async fn get_course_threads(
        &self,
        course_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        self.repo.get_course_threads(course_id, params).await
    }

    async fn get_student_threads(
        &self,
        student_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        self.repo.get_student_threads(student_id, params).await
    }

    async fn create_post(&self, cmd: CreatePostCommand) -> DomainResult<DiscussionPost> {
        let post = DiscussionPost {
            id: EntityId::new(),
            thread_id: cmd.thread_id,
            author_id: cmd.author_id,
            content: cmd.content,
            parent_id: cmd.parent_id,
            is_edited: false,
            edited_at: None,
            like_count: 0,
            reply_count: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            version: 1,
        };

        self.repo.create_post(&post).await?;
        Ok(post)
    }

    async fn get_post(&self, id: EntityId) -> DomainResult<DiscussionPost> {
        self.repo
            .get_post(id)
            .await?
            .ok_or(DomainError::NotFound("Post not found".into()))
    }

    async fn update_post(
        &self,
        id: EntityId,
        cmd: UpdatePostCommand,
    ) -> DomainResult<DiscussionPost> {
        let mut post = self.get_post(id).await?;

        post.content = cmd.content;
        post.is_edited = true;
        post.edited_at = Some(chrono::Utc::now());

        post.updated_at = chrono::Utc::now();
        self.repo.update_post(&post).await?;
        Ok(post)
    }

    async fn delete_post(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete_post(id).await
    }

    async fn list_thread_posts(
        &self,
        thread_id: EntityId,
        params: PostListParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>> {
        self.repo.list_thread_posts(thread_id, params).await
    }

    async fn mark_as_solution(
        &self,
        post_id: EntityId,
        _author_id: EntityId,
    ) -> DomainResult<DiscussionPost> {
        self.repo.mark_as_solution(post_id).await?;
        self.get_post(post_id).await
    }

    async fn like_post(
        &self,
        post_id: EntityId,
        user_id: EntityId,
        reaction: ReactionType,
    ) -> DomainResult<DiscussionReaction> {
        let reaction = DiscussionReaction {
            id: EntityId::new(),
            post_id,
            user_id,
            reaction_type: reaction,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            version: 1,
        };

        self.repo.add_reaction(&reaction).await?;
        Ok(reaction)
    }

    async fn unlike_post(&self, post_id: EntityId, user_id: EntityId) -> DomainResult<()> {
        self.repo.remove_reaction(post_id, user_id).await
    }

    async fn get_post_reactions(&self, post_id: EntityId) -> DomainResult<Vec<DiscussionReaction>> {
        self.repo.get_post_reactions(post_id).await
    }

    async fn subscribe_to_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()> {
        self.repo.subscribe_to_thread(thread_id, user_id).await
    }

    async fn unsubscribe_from_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()> {
        self.repo.unsubscribe_from_thread(thread_id, user_id).await
    }

    async fn get_thread_subscribers(&self, thread_id: EntityId) -> DomainResult<Vec<EntityId>> {
        self.repo.get_thread_subscribers(thread_id).await
    }

    async fn search_threads(
        &self,
        params: ThreadSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        self.repo.search_threads(params).await
    }

    async fn search_posts(
        &self,
        params: PostSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>> {
        self.repo.search_posts(params).await
    }
}
