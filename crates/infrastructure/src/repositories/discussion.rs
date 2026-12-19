//! Discussion Repository Implementation

use crate::repositories::discussion::DiscussionRepository;
use application::ports::*;
use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;

/// Discussion Repository Implementation
pub struct DiscussionRepositoryImpl {
    pool: Arc<PgPool>,
}

impl DiscussionRepositoryImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DiscussionRepository for DiscussionRepositoryImpl {
    async fn create_thread(&self, thread: &DiscussionThread) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO discussion_threads (
                id, course_id, author_id, title, content, is_pinned, is_locked,
                is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by,
                created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
            thread.id.0 as uuid::Uuid,
            thread.course_id.0 as uuid::Uuid,
            thread.author_id.0 as uuid::Uuid,
            thread.title,
            thread.content,
            thread.is_pinned,
            thread.is_locked,
            thread.is_anonymous_allowed,
            thread.view_count as i32,
            thread.reply_count as i32,
            thread.last_post_at,
            thread.last_post_by.map(|id| id.0 as uuid::Uuid),
            thread.created_at,
            thread.updated_at
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn get_thread(&self, id: EntityId) -> DomainResult<Option<DiscussionThread>> {
        let row = sqlx::query!(
            r#"
            SELECT id, course_id, author_id, title, content, is_pinned, is_locked,
                   is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by,
                   created_at, updated_at
            FROM discussion_threads WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| DiscussionThread {
            id: EntityId(uuid::Uuid::from_bytes(r.id.as_bytes().try_into().unwrap())),
            course_id: EntityId(uuid::Uuid::from_bytes(
                r.course_id.as_bytes().try_into().unwrap(),
            )),
            author_id: EntityId(uuid::Uuid::from_bytes(
                r.author_id.as_bytes().try_into().unwrap(),
            )),
            title: r.title,
            content: r.content,
            is_pinned: r.is_pinned,
            is_locked: r.is_locked,
            is_anonymous_allowed: r.is_anonymous_allowed,
            view_count: r.view_count as u32,
            reply_count: r.reply_count as u32,
            last_post_at: r.last_post_at,
            last_post_by: r
                .last_post_by
                .map(|id| EntityId(uuid::Uuid::from_bytes(id.as_bytes().try_into().unwrap()))),
            created_at: r.created_at,
            updated_at: r.updated_at,
        }))
    }

    async fn update_thread(&self, thread: &DiscussionThread) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE discussion_threads SET
                title = $2, content = $3, is_pinned = $4, is_locked = $5,
                is_anonymous_allowed = $6, view_count = $7, reply_count = $8,
                last_post_at = $9, last_post_by = $10, updated_at = $11
            WHERE id = $1
            "#,
            thread.id.0 as uuid::Uuid,
            thread.title,
            thread.content,
            thread.is_pinned,
            thread.is_locked,
            thread.is_anonymous_allowed,
            thread.view_count as i32,
            thread.reply_count as i32,
            thread.last_post_at,
            thread.last_post_by.map(|id| id.0 as uuid::Uuid),
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn delete_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM discussion_threads WHERE id = $1",
            id.0 as uuid::Uuid
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list_threads(
        &self,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        let mut query = "SELECT * FROM discussion_threads WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn sqlx::Encode<'_, sqlx::Postgres> + Send + Sync>> = Vec::new();

        if let Some(status) = params.filters.status {
            params.push(Box::new(status.to_string()));
        }
        if let Some(author_id) = params.filters.author_id {
            params.push(Box::new(author_id.0 as uuid::Uuid));
        }
        if let Some(is_pinned) = params.filters.is_pinned {
            params.push(Box::new(is_pinned));
        }
        if let Some(is_locked) = params.filters.is_locked {
            params.push(Box::new(is_locked));
        }

        // This is a simplified implementation - in reality you'd build dynamic SQL
        // For now, return empty results
        Ok(PaginatedResult::new(vec![], 0, params.pagination))
    }

    async fn get_course_threads(
        &self,
        course_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        let rows = sqlx::query!(
            r#"
            SELECT dt.*, u.first_name, u.last_name, u.email
            FROM discussion_threads dt
            LEFT JOIN users u ON dt.author_id = u.id
            WHERE dt.course_id = $1
            ORDER BY dt.is_pinned DESC, dt.last_post_at DESC NULLS LAST, dt.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            course_id.0 as uuid::Uuid,
            params.pagination.per_page as i64,
            params.pagination.offset() as i64
        )
        .fetch_all(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        let threads: Vec<DiscussionThread> = rows
            .into_iter()
            .map(|r| DiscussionThread {
                id: EntityId(uuid::Uuid::from_bytes(r.id.as_bytes().try_into().unwrap())),
                course_id: EntityId(uuid::Uuid::from_bytes(
                    r.course_id.as_bytes().try_into().unwrap(),
                )),
                author_id: EntityId(uuid::Uuid::from_bytes(
                    r.author_id.as_bytes().try_into().unwrap(),
                )),
                title: r.title,
                content: r.content,
                is_pinned: r.is_pinned,
                is_locked: r.is_locked,
                is_anonymous_allowed: r.is_anonymous_allowed,
                view_count: r.view_count as u32,
                reply_count: r.reply_count as u32,
                last_post_at: r.last_post_at,
                last_post_by: r
                    .last_post_by
                    .map(|id| EntityId(uuid::Uuid::from_bytes(id.as_bytes().try_into().unwrap()))),
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect();

        let total = sqlx::query!(
            "SELECT COUNT(*) FROM discussion_threads WHERE course_id = $1",
            course_id.0 as uuid::Uuid
        )
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?
        .count
        .unwrap_or(0) as u64;

        Ok(PaginatedResult::new(
            threads,
            total,
            Pagination {
                page: 1,
                per_page: 20,
            },
        ))
    }

    async fn get_student_threads(
        &self,
        student_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        Ok(PaginatedResult::new(vec![], 0, Pagination::default()))
    }

    async fn pin_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        sqlx::query!(
            "UPDATE discussion_threads SET is_pinned = true, updated_at = $2 WHERE id = $1",
            id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        self.get_thread(id).await.map(|opt| opt.unwrap())
    }

    async fn unpin_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        sqlx::query!(
            "UPDATE discussion_threads SET is_pinned = false, updated_at = $2 WHERE id = $1",
            id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        self.get_thread(id).await.map(|opt| opt.unwrap())
    }

    async fn lock_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        sqlx::query!(
            "UPDATE discussion_threads SET is_locked = true, updated_at = $2 WHERE id = $1",
            id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        self.get_thread(id).await.map(|opt| opt.unwrap())
    }

    async fn unlock_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        sqlx::query!(
            "UPDATE discussion_threads SET is_locked = false, updated_at = $2 WHERE id = $1",
            id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        self.get_thread(id).await.map(|opt| opt.unwrap())
    }

    async fn resolve_thread(&self, id: EntityId) -> DomainResult<DiscussionThread> {
        sqlx::query!(
            "UPDATE discussion_threads SET is_locked = true, updated_at = $2 WHERE id = $1",
            id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        self.get_thread(id).await.map(|opt| opt.unwrap())
    }

    async fn get_course_threads(
        &self,
        course_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        self.get_course_threads(course_id, params).await
    }

    async fn get_student_threads(
        &self,
        student_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        Ok(PaginatedResult::new(vec![], 0, Pagination::default()))
    }

    async fn get_thread_with_details(
        &self,
        id: EntityId,
        user_id: Option<EntityId>,
    ) -> DomainResult<Option<DiscussionThreadWithDetails>> {
        let thread_opt = self.get_thread(id).await?;
        if let Some(thread) = thread_opt {
            Ok(Some(DiscussionThreadWithDetails {
                thread,
                author_name: None,
                course_name: None,
                post_count: 0,
                is_subscribed: false,
                user_reaction: None,
            }))
        } else {
            Ok(None)
        }
    }

    async fn create_post(&self, post: &DiscussionPost) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO discussion_posts (
                id, thread_id, author_id, content, parent_id, is_solution,
                is_edited, edited_at, like_count, reply_count, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
            post.id.0 as uuid::Uuid,
            post.thread_id.0 as uuid::Uuid,
            post.author_id.0 as uuid::Uuid,
            post.content,
            post.parent_id.map(|id| id.0 as uuid::Uuid),
            post.is_solution,
            post.is_edited,
            post.edited_at,
            post.like_count as i32,
            post.reply_count as i32,
            post.created_at,
            post.updated_at
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn get_post(&self, id: EntityId) -> DomainResult<Option<DiscussionPost>> {
        let row = sqlx::query!(
            "SELECT * FROM discussion_posts WHERE id = $1",
            id.0 as uuid::Uuid
        )
        .fetch_optional(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(row.map(|r| DiscussionPost {
            id: EntityId(uuid::Uuid::from_bytes(r.id.as_bytes().try_into().unwrap())),
            thread_id: EntityId(uuid::Uuid::from_bytes(
                r.thread_id.as_bytes().try_into().unwrap(),
            )),
            author_id: EntityId(uuid::Uuid::from_bytes(
                r.author_id.as_bytes().try_into().unwrap(),
            )),
            content: r.content,
            parent_id: r
                .parent_id
                .map(|id| EntityId(uuid::Uuid::from_bytes(id.as_bytes().try_into().unwrap()))),
            is_solution: r.is_solution,
            is_edited: r.is_edited,
            edited_at: r.edited_at,
            like_count: r.like_count as u32,
            reply_count: r.reply_count as u32,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }))
    }

    async fn update_post(&self, post: &DiscussionPost) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE discussion_posts SET
                content = $2, is_solution = $3, is_edited = $4, edited_at = $5, updated_at = $6
            WHERE id = $1
            "#,
            post.id.0 as uuid::Uuid,
            post.content,
            post.is_solution,
            post.is_edited,
            post.edited_at,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn delete_post(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM discussion_posts WHERE id = $1",
            id.0 as uuid::Uuid
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn list_thread_posts(
        &self,
        thread_id: EntityId,
        params: PostListParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>> {
        Ok(PaginatedResult::new(vec![], 0, params.pagination))
    }

    async fn mark_as_solution(&self, post_id: EntityId) -> DomainResult<DiscussionPost> {
        sqlx::query!(
            "UPDATE discussion_posts SET is_solution = true, updated_at = $2 WHERE id = $1",
            post_id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        self.get_post(post_id).await.map(|opt| opt.unwrap())
    }

    async fn get_thread_posts_with_details(
        &self,
        thread_id: EntityId,
        user_id: Option<EntityId>,
        params: PostListParams,
    ) -> DomainResult<PaginatedResult<DiscussionPostWithDetails>> {
        Ok(PaginatedResult::new(vec![], 0, params.pagination))
    }

    async fn add_reaction(&self, reaction: &DiscussionReaction) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO discussion_reactions (id, post_id, user_id, reaction_type, created_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (post_id, user_id) DO UPDATE SET reaction_type = $4, created_at = $5
            "#,
            reaction.id.0 as uuid::Uuid,
            reaction.post_id.0 as uuid::Uuid,
            reaction.user_id.0 as uuid::Uuid,
            reaction.reaction_type.to_string(),
            reaction.created_at
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn remove_reaction(&self, post_id: EntityId, user_id: EntityId) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM discussion_reactions WHERE post_id = $1 AND user_id = $2",
            post_id.0 as uuid::Uuid,
            user_id.0 as uuid::Uuid
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn get_post_reactions(&self, post_id: EntityId) -> DomainResult<Vec<DiscussionReaction>> {
        let rows = sqlx::query!(
            "SELECT * FROM discussion_reactions WHERE post_id = $1",
            post_id.0 as uuid::Uuid
        )
        .fetch_all(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| DiscussionReaction {
                id: EntityId(uuid::Uuid::from_bytes(r.id.as_bytes().try_into().unwrap())),
                post_id: EntityId(uuid::Uuid::from_bytes(
                    r.post_id.as_bytes().try_into().unwrap(),
                )),
                user_id: EntityId(uuid::Uuid::from_bytes(
                    r.user_id.as_bytes().try_into().unwrap(),
                )),
                reaction_type: match r.reaction_type.as_str() {
                    "Like" => ReactionType::Like,
                    "Helpful" => ReactionType::Helpful,
                    "Insightful" => ReactionType::Insightful,
                    "Confused" => ReactionType::Confused,
                    "Disagree" => ReactionType::Disagree,
                    _ => ReactionType::Like,
                },
                created_at: r.created_at,
            })
            .collect())
    }

    async fn subscribe_to_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()> {
        sqlx::query!(
            "INSERT INTO thread_subscriptions (thread_id, user_id, created_at) VALUES ($1, $2, $3)
             ON CONFLICT (thread_id, user_id) DO NOTHING",
            thread_id.0 as uuid::Uuid,
            user_id.0 as uuid::Uuid,
            chrono::Utc::now()
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn unsubscribe_from_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()> {
        sqlx::query!(
            "DELETE FROM thread_subscriptions WHERE thread_id = $1 AND user_id = $2",
            thread_id.0 as uuid::Uuid,
            user_id.0 as uuid::Uuid
        )
        .execute(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn get_thread_subscribers(&self, thread_id: EntityId) -> DomainResult<Vec<EntityId>> {
        let rows = sqlx::query!(
            "SELECT user_id FROM thread_subscriptions WHERE thread_id = $1",
            thread_id.0 as uuid::Uuid
        )
        .fetch_all(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(rows
            .into_iter()
            .map(|r| {
                EntityId(uuid::Uuid::from_bytes(
                    r.user_id.as_bytes().try_into().unwrap(),
                ))
            })
            .collect())
    }

    async fn is_subscribed(&self, thread_id: EntityId, user_id: EntityId) -> DomainResult<bool> {
        let count = sqlx::query!(
            "SELECT COUNT(*) FROM thread_subscriptions WHERE thread_id = $1 AND user_id = $2",
            thread_id.0 as uuid::Uuid,
            user_id.0 as uuid::Uuid
        )
        .fetch_one(&*self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?
        .count
        .unwrap_or(0);
        Ok(count > 0)
    }

    async fn search_threads(
        &self,
        params: ThreadSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        Ok(PaginatedResult::new(vec![], 0, params.pagination))
    }

    async fn search_posts(
        &self,
        params: PostSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>> {
        Ok(PaginatedResult::new(vec![], 0, params.pagination))
    }
}
