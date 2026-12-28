//! Discussion Repository Implementation

use application::common::{PostListParams, ThreadListParams};
use application::ports::DiscussionRepository;
use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use std::str::FromStr;
use ulid::Ulid;

#[derive(Clone)]
pub struct DiscussionRepositoryImpl {
    pool: PgPool,
}

impl DiscussionRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DiscussionRepository for DiscussionRepositoryImpl {
    async fn create_thread(&self, thread: &DiscussionThread) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO discussion_threads (id, course_id, author_id, title, content, is_pinned, is_locked, is_resolved, is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)",
        )
        .bind(uuid::Uuid::from_bytes(thread.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(thread.course_id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(thread.author_id.0.to_bytes()))
        .bind(&thread.title)
        .bind(&thread.content)
        .bind(thread.is_pinned)
        .bind(thread.is_locked)
        .bind(thread.is_resolved)
        .bind(thread.is_anonymous_allowed)
        .bind(thread.view_count as i32)
        .bind(thread.reply_count as i32)
        .bind(thread.last_post_at)
        .bind(thread.last_post_by.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(thread.created_at)
        .bind(thread.updated_at)
        .bind(thread.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_thread(&self, id: EntityId) -> DomainResult<Option<DiscussionThread>> {
        let row = sqlx::query(
            "SELECT id, course_id, author_id, title, content, is_pinned, is_locked, is_resolved, is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by, created_at, updated_at, version
             FROM discussion_threads WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_thread))
    }

    async fn update_thread(&self, thread: &DiscussionThread) -> DomainResult<()> {
        sqlx::query(
            "UPDATE discussion_threads SET course_id = $2, author_id = $3, title = $4, content = $5,
             is_pinned = $6, is_locked = $7, is_resolved = $8, is_anonymous_allowed = $9, view_count = $10,
             reply_count = $11, last_post_at = $12, last_post_by = $13, updated_at = $14, version = $15
             WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(thread.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(thread.course_id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(thread.author_id.0.to_bytes()))
        .bind(&thread.title)
        .bind(&thread.content)
        .bind(thread.is_pinned)
        .bind(thread.is_locked)
        .bind(thread.is_resolved)
        .bind(thread.is_anonymous_allowed)
        .bind(thread.view_count as i32)
        .bind(thread.reply_count as i32)
        .bind(thread.last_post_at)
        .bind(thread.last_post_by.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(thread.updated_at)
        .bind(thread.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM discussion_threads WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_threads(
        &self,
        params: ThreadListParams,
    ) -> DomainResult<domain::PaginatedResult<DiscussionThread>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, course_id, author_id, title, content, is_pinned, is_locked, is_resolved, is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by, created_at, updated_at, version
             FROM discussion_threads",
        );

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<DiscussionThread> = rows.into_iter().map(map_row_to_thread).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM discussion_threads")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_course_threads(
        &self,
        course_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<domain::PaginatedResult<DiscussionThread>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, course_id, author_id, title, content, is_pinned, is_locked, is_resolved, is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by, created_at, updated_at, version
             FROM discussion_threads WHERE course_id = $1",
        );
        query.push_str(&format!(
            " ORDER BY created_at DESC LIMIT {} OFFSET {}",
            limit, offset
        ));

        let rows = sqlx::query(&query)
            .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
            .fetch_all(&self.pool)
            .await?;

        let items: Vec<DiscussionThread> = rows.into_iter().map(map_row_to_thread).collect();

        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM discussion_threads WHERE course_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
        .fetch_one(&self.pool)
        .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_student_threads(
        &self,
        student_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<domain::PaginatedResult<DiscussionThread>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, course_id, author_id, title, content, is_pinned, is_locked, is_resolved, is_anonymous_allowed, view_count, reply_count, last_post_at, last_post_by, created_at, updated_at, version
             FROM discussion_threads WHERE author_id = $1",
        );
        query.push_str(&format!(
            " ORDER BY created_at DESC LIMIT {} OFFSET {}",
            limit, offset
        ));

        let rows = sqlx::query(&query)
            .bind(uuid::Uuid::from_bytes(student_id.0.to_bytes()))
            .fetch_all(&self.pool)
            .await?;

        let items: Vec<DiscussionThread> = rows.into_iter().map(map_row_to_thread).collect();

        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM discussion_threads WHERE author_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(student_id.0.to_bytes()))
        .fetch_one(&self.pool)
        .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn pin_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("UPDATE discussion_threads SET is_pinned = true, updated_at = $2 WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .bind(chrono::Utc::now())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn unpin_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("UPDATE discussion_threads SET is_pinned = false, updated_at = $2 WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .bind(chrono::Utc::now())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn lock_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("UPDATE discussion_threads SET is_locked = true, updated_at = $2 WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .bind(chrono::Utc::now())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn unlock_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("UPDATE discussion_threads SET is_locked = false, updated_at = $2 WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .bind(chrono::Utc::now())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn resolve_thread(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query(
            "UPDATE discussion_threads SET is_resolved = true, updated_at = $2 WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_thread_with_details(
        &self,
        id: EntityId,
        _user_id: Option<EntityId>,
    ) -> DomainResult<Option<application::ports::DiscussionThreadWithDetails>> {
        let thread = self.get_thread(id).await?;
        if let Some(thread) = thread {
            Ok(Some(application::ports::DiscussionThreadWithDetails {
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
        sqlx::query(
            "INSERT INTO discussion_posts (id, thread_id, author_id, content, parent_id, is_edited, edited_at, like_count, reply_count, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(uuid::Uuid::from_bytes(post.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(post.thread_id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(post.author_id.0.to_bytes()))
        .bind(&post.content)
        .bind(post.parent_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(post.is_edited)
        .bind(post.edited_at)
        .bind(post.like_count as i32)
        .bind(post.reply_count as i32)
        .bind(post.created_at)
        .bind(post.updated_at)
        .bind(post.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_post(&self, id: EntityId) -> DomainResult<Option<DiscussionPost>> {
        let row = sqlx::query(
            "SELECT id, thread_id, author_id, content, parent_id, is_edited, edited_at, like_count, reply_count, created_at, updated_at, version
             FROM discussion_posts WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_post))
    }

    async fn update_post(&self, post: &DiscussionPost) -> DomainResult<()> {
        sqlx::query(
            "UPDATE discussion_posts SET thread_id = $2, author_id = $3, content = $4, parent_id = $5,
             is_edited = $6, edited_at = $7, like_count = $8, reply_count = $9, updated_at = $10, version = $11
             WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(post.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(post.thread_id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(post.author_id.0.to_bytes()))
        .bind(&post.content)
        .bind(post.parent_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(post.is_edited)
        .bind(post.edited_at)
        .bind(post.like_count as i32)
        .bind(post.reply_count as i32)
        .bind(post.updated_at)
        .bind(post.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete_post(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM discussion_posts WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_thread_posts(
        &self,
        thread_id: EntityId,
        params: PostListParams,
    ) -> DomainResult<domain::PaginatedResult<DiscussionPost>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, thread_id, author_id, content, parent_id, is_edited, edited_at, like_count, reply_count, created_at, updated_at, version
             FROM discussion_posts WHERE thread_id = $1",
        );
        query.push_str(&format!(
            " ORDER BY created_at ASC LIMIT {} OFFSET {}",
            limit, offset
        ));

        let rows = sqlx::query(&query)
            .bind(uuid::Uuid::from_bytes(thread_id.0.to_bytes()))
            .fetch_all(&self.pool)
            .await?;

        let items: Vec<DiscussionPost> = rows.into_iter().map(map_row_to_post).collect();

        let total = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM discussion_posts WHERE thread_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(thread_id.0.to_bytes()))
        .fetch_one(&self.pool)
        .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn mark_as_solution(&self, post_id: EntityId) -> DomainResult<()> {
        // No is_solution column on DiscussionPost; no-op for schema compatibility
        let _ = post_id;
        Ok(())
    }

    async fn get_thread_posts_with_details(
        &self,
        _thread_id: EntityId,
        _user_id: Option<EntityId>,
        _params: PostListParams,
    ) -> DomainResult<domain::PaginatedResult<application::ports::DiscussionPostWithDetails>> {
        Ok(domain::PaginatedResult::new(
            vec![],
            0,
            1,
            20,
        ))
    }

    async fn add_reaction(&self, reaction: &DiscussionReaction) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO discussion_reactions (id, post_id, user_id, reaction_type, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(uuid::Uuid::from_bytes(reaction.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(reaction.post_id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(reaction.user_id.0.to_bytes()))
        .bind(reaction.reaction_type.as_ref())
        .bind(reaction.created_at)
        .bind(reaction.updated_at)
        .bind(reaction.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn remove_reaction(&self, post_id: EntityId, user_id: EntityId) -> DomainResult<()> {
        sqlx::query(
            "DELETE FROM discussion_reactions WHERE post_id = $1 AND user_id = $2",
        )
        .bind(uuid::Uuid::from_bytes(post_id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(user_id.0.to_bytes()))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_post_reactions(&self, post_id: EntityId) -> DomainResult<Vec<DiscussionReaction>> {
        let rows = sqlx::query(
            "SELECT id, post_id, user_id, reaction_type, created_at, updated_at, version
             FROM discussion_reactions WHERE post_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(post_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_reaction).collect())
    }

    async fn subscribe_to_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()> {
        let _ = (thread_id, user_id);
        Ok(())
    }

    async fn unsubscribe_from_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()> {
        let _ = (thread_id, user_id);
        Ok(())
    }

    async fn get_thread_subscribers(&self, _thread_id: EntityId) -> DomainResult<Vec<EntityId>> {
        Ok(vec![])
    }

    async fn is_subscribed(
        &self,
        _thread_id: EntityId,
        _user_id: EntityId,
    ) -> DomainResult<bool> {
        Ok(false)
    }

    async fn search_threads(
        &self,
        _params: application::common::ThreadSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>> {
        Ok(PaginatedResult::new(vec![], 0, 1, 20))
    }

    async fn search_posts(
        &self,
        _params: application::common::PostSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>> {
        Ok(PaginatedResult::new(vec![], 0, 1, 20))
    }
}

fn map_row_to_thread(row: sqlx::postgres::PgRow) -> DiscussionThread {
    DiscussionThread {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        course_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("course_id").into_bytes(),
        )),
        author_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("author_id").into_bytes(),
        )),
        title: row.get("title"),
        content: row.get("content"),
        is_pinned: row.get("is_pinned"),
        is_locked: row.get("is_locked"),
        is_resolved: row.get("is_resolved"),
        is_anonymous_allowed: row.get("is_anonymous_allowed"),
        view_count: row.get::<i32, _>("view_count") as u32,
        reply_count: row.get::<i32, _>("reply_count") as u32,
        last_post_at: row.get("last_post_at"),
        last_post_by: row
            .get::<Option<uuid::Uuid>, _>("last_post_by")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}

fn map_row_to_post(row: sqlx::postgres::PgRow) -> DiscussionPost {
    DiscussionPost {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        thread_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("thread_id").into_bytes(),
        )),
        author_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("author_id").into_bytes(),
        )),
        content: row.get("content"),
        parent_id: row
            .get::<Option<uuid::Uuid>, _>("parent_id")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        is_edited: row.get("is_edited"),
        edited_at: row.get("edited_at"),
        like_count: row.get::<i32, _>("like_count") as u32,
        reply_count: row.get::<i32, _>("reply_count") as u32,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}

fn map_row_to_reaction(row: sqlx::postgres::PgRow) -> DiscussionReaction {
    DiscussionReaction {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        post_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("post_id").into_bytes(),
        )),
        user_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("user_id").into_bytes(),
        )),
        reaction_type: ReactionType::from_str(&row.get::<String, _>("reaction_type")).unwrap(),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
