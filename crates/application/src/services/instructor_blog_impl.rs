//! Instructor Blog Service Implementation

use crate::common::{
    InstructorBlogPost, InstructorBlogListParams, PaginatedResult, Pagination, EntityId,
};
use crate::services::instructor_blog::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Instructor Blog Service Implementation
pub struct InstructorBlogServiceImpl {
    pool: PgPool,
}

impl InstructorBlogServiceImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_blog_post(&self, row: sqlx::postgres::PgRow) -> InstructorBlogPost {
        InstructorBlogPost {
            id: EntityId::from(Uuid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            author_id: EntityId::from(Uuid::from_bytes(row.get::<Uuid, _>("author_id").into_bytes())),
            title: row.get("title"),
            slug: row.get("slug"),
            content: row.get("content"),
            excerpt: row.get("excerpt"),
            featured_image: row.get("featured_image"),
            status: row.get("status"),
            published_at: row.get("published_at"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
}

#[async_trait]
pub trait InstructorBlogService: Send + Sync {
    async fn list_blogs(
        &self,
        instructor_id: EntityId,
        params: InstructorBlogListParams,
    ) -> DomainResult<PaginatedResult<InstructorBlogPost>>;

    async fn create_blog(
        &self,
        instructor_id: EntityId,
        cmd: InstructorBlogCreate,
    ) -> DomainResult<InstructorBlogPost>;

    async fn update_blog(
        &self,
        blog_id: EntityId,
        cmd: InstructorBlogUpdate,
    ) -> DomainResult<InstructorBlogPost>;

    async fn delete_blog(&self, blog_id: EntityId) -> DomainResult<()>;

    async fn publish_blog(&self, blog_id: EntityId) -> DomainResult<InstructorBlogPost>;

    async fn archive_blog(&self, blog_id: EntityId) -> DomainResult<InstructorBlogPost>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstructorBlogCreate {
    pub title: String,
    pub slug: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstructorBlogUpdate {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub content: Option<String>,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
    pub status: Option<String>,
}

impl InstructorBlogServiceImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl InstructorBlogService for InstructorBlogServiceImpl {
    async fn list_blogs(
        &self,
        instructor_id: EntityId,
        params: InstructorBlogListParams,
    ) -> DomainResult<PaginatedResult<InstructorBlogPost>> {
        let pagination = Pagination {
            page: params.page.unwrap_or(1),
            per_page: params.per_page.unwrap_or(20),
        };

        let author_id = Uuid::from_bytes(instructor_id.into_bytes());
        
        // Build query dynamically to avoid sqlx::query! macro requiring DATABASE_URL at compile time
        let query = sqlx::query(
            "SELECT * FROM instructor_blog_posts WHERE author_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3"
        )
        .bind(author_id)
        .bind(pagination.per_page as i64)
        .bind(((pagination.page - 1) * pagination.per_page) as i64);

        let rows = query
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?;

        let count_query = sqlx::query(
            "SELECT COUNT(*) FROM instructor_blog_posts WHERE author_id = $1"
        )
        .bind(author_id);

        let total = count_query
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .get::<i64, _>(0) as u64;

        let mapped: Vec<InstructorBlogPost> = rows.into_iter().map(|r| self.map_blog_post(r)).collect();

        Ok(PaginatedResult::new(mapped, total, pagination))
    }

    async fn create_blog(
        &self,
        instructor_id: EntityId,
        cmd: InstructorBlogCreate,
    ) -> DomainResult<InstructorBlogPost> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();
        let status = cmd.status.unwrap_or_else(|| "Draft".to_string());
        let published_at = if status == "Published" { Some(now) } else { None };
        let author_id = Uuid::from_bytes(instructor_id.into_bytes());

        let query = sqlx::query(
            r#"
            INSERT INTO instructor_blog_posts (id, author_id, title, slug, content, excerpt, featured_image, status, published_at, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#
        )
        .bind(id)
        .bind(author_id)
        .bind(&cmd.title)
        .bind(&cmd.slug)
        .bind(&cmd.content)
        .bind(&cmd.excerpt)
        .bind(&cmd.featured_image)
        .bind(&status)
        .bind(published_at)
        .bind(now)
        .bind(now);

        query
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(InstructorBlogPost {
            id: EntityId::from(Uuid::from_bytes(id.into_bytes())),
            author_id: instructor_id,
            title: cmd.title,
            slug: cmd.slug,
            content: cmd.content,
            excerpt: cmd.excerpt,
            featured_image: cmd.featured_image,
            status,
            published_at: published_at.map(|dt| dt.to_rfc3339()),
            created_at: now.to_rfc3339(),
            updated_at: now.to_rfc3339(),
        })
    }

    async fn update_blog(
        &self,
        blog_id: EntityId,
        cmd: InstructorBlogUpdate,
    ) -> DomainResult<InstructorBlogPost> {
        let blog = self.get_blog(blog_id).await?;

        let mut updated = blog;
        if let Some(title) = cmd.title {
            updated.title = title;
        }
        if let Some(slug) = cmd.slug {
            updated.slug = slug;
        }
        if let Some(content) = cmd.content {
            updated.content = content;
        }
        if let Some(excerpt) = cmd.excerpt {
            updated.excerpt = Some(excerpt);
        }
        if let Some(featured_image) = cmd.featured_image {
            updated.featured_image = Some(featured_image);
        }
        if let Some(status) = cmd.status {
            if status == "Published" && blog.status != "Published" {
                updated.published_at = Some(Utc::now().to_rfc3339());
            }
            updated.status = status;
        }
        updated.updated_at = Utc::now().to_rfc3339();

        let query = sqlx::query(
            "UPDATE instructor_blog_posts SET title = $1, slug = $2, content = $3, excerpt = $4, featured_image = $5, status = $6, published_at = $7, updated_at = $8 WHERE id = $9"
        )
        .bind(&updated.title)
        .bind(&updated.slug)
        .bind(&updated.content)
        .bind(&updated.excerpt)
        .bind(&updated.featured_image)
        .bind(&updated.status)
        .bind(&updated.published_at)
        .bind(&updated.updated_at)
        .bind(Uuid::from_bytes(blog_id.into_bytes()));

        query
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?;

        Ok(updated)
    }

    async fn delete_blog(&self, blog_id: EntityId) -> DomainResult<()> {
        let query = sqlx::query(
            "DELETE FROM instructor_blog_posts WHERE id = $1"
        )
        .bind(Uuid::from_bytes(blog_id.into_bytes()));

        query
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?;
        Ok(())
    }

    async fn publish_blog(&self, blog_id: EntityId) -> DomainResult<InstructorBlogPost> {
        let blog = self.get_blog(blog_id).await?;

        if blog.status == "Published" {
            return Ok(blog);
        }

        let now = chrono::Utc::now();
        let query = sqlx::query(
            "UPDATE instructor_blog_posts SET status = $1, published_at = $2, updated_at = $3 WHERE id = $4"
        )
        .bind("Published")
        .bind(now)
        .bind(now)
        .bind(Uuid::from_bytes(blog_id.into_bytes()));

        query
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_blog(blog_id).await
    }

    async fn archive_blog(&self, blog_id: EntityId) -> DomainResult<InstructorBlogPost> {
        let blog = self.get_blog(blog_id).await?;

        if blog.status == "Archived" {
            return Ok(blog);
        }

        let now = chrono::Utc::now();
        let query = sqlx::query(
            "UPDATE instructor_blog_posts SET status = $1, updated_at = $2 WHERE id = $3"
        )
        .bind("Archived")
        .bind(now)
        .bind(Uuid::from_bytes(blog_id.into_bytes()));

        query
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?;

        self.get_blog(blog_id).await
    }
}

impl InstructorBlogServiceImpl {
    async fn get_blog(&self, blog_id: EntityId) -> DomainResult<InstructorBlogPost> {
        let query = sqlx::query(
            "SELECT * FROM instructor_blog_posts WHERE id = $1"
        )
        .bind(Uuid::from_bytes(blog_id.into_bytes()));

        let row = query
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .ok_or(DomainError::NotFound("Blog post not found".into()))?;

        Ok(self.map_blog_post(row))
    }
}