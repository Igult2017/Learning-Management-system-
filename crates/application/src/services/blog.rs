//! Blog/CMS service for institutional blog posts

use crate::common::{EntityId, PaginatedResult, Pagination};
use crate::ports::BlogRepository;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::{
    errors::{DomainError, DomainResult},
    BlogPost, BlogPostStatus,
};
use std::sync::Arc;

/// Blog Service trait
#[async_trait]
pub trait BlogService: Send + Sync {
    async fn create_post(&self, cmd: CreateBlogPostCommand) -> DomainResult<BlogPost>;
    async fn get_post(&self, id: EntityId) -> DomainResult<BlogPost>;
    async fn get_post_by_slug(&self, slug: String) -> DomainResult<BlogPost>;
    async fn update_post(
        &self,
        id: EntityId,
        cmd: UpdateBlogPostCommand,
    ) -> DomainResult<BlogPost>;
    async fn delete_post(&self, id: EntityId) -> DomainResult<()>;
    async fn list_posts(
        &self,
        params: BlogListParams,
    ) -> DomainResult<PaginatedResult<BlogPost>>;
    async fn get_published_posts(
        &self,
        params: BlogListParams,
    ) -> DomainResult<PaginatedResult<BlogPost>>;
    async fn publish_post(&self, id: EntityId) -> DomainResult<BlogPost>;
    async fn archive_post(&self, id: EntityId) -> DomainResult<BlogPost>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateBlogPostCommand {
    pub author_id: EntityId,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateBlogPostCommand {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub content: Option<String>,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
    pub status: Option<BlogPostStatus>,
}

/// List params
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BlogListParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
    pub status: Option<String>,
    pub author_id: Option<EntityId>,
}

/// Default implementation
pub struct BlogServiceImpl {
    repo: Arc<dyn BlogRepository>,
}

impl BlogServiceImpl {
    pub fn new(repo: Arc<dyn BlogRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl BlogService for BlogServiceImpl {
    async fn create_post(&self, cmd: CreateBlogPostCommand) -> DomainResult<BlogPost> {
        let post = BlogPost::new(
            cmd.title,
            cmd.slug,
            cmd.content,
            cmd.excerpt,
            cmd.author_id,
            "Author".to_string(), // Would look up actual name
        );
        self.repo.create(&post).await?;
        Ok(post)
    }

    async fn get_post(&self, id: EntityId) -> DomainResult<BlogPost> {
        self.repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound(format!("Blog post {id} not found")))
    }

    async fn get_post_by_slug(&self, slug: String) -> DomainResult<BlogPost> {
        self.repo
            .get_by_slug(slug)
            .await?
            .ok_or(DomainError::NotFound(format!("Blog post '{slug}' not found")))
    }

    async fn update_post(
        &self,
        id: EntityId,
        cmd: UpdateBlogPostCommand,
    ) -> DomainResult<BlogPost> {
        let mut post = self.get_post(id).await?;
        if let Some(title) = cmd.title {
            post.title = title;
        }
        if let Some(slug) = cmd.slug {
            post.slug = slug;
        }
        if let Some(content) = cmd.content {
            post.content = content;
        }
        if let Some(excerpt) = cmd.excerpt {
            post.excerpt = excerpt;
        }
        if let Some(featured_image) = cmd.featured_image {
            post.featured_image = featured_image;
        }
        if let Some(status) = cmd.status {
            post.status = status;
            if status == BlogPostStatus::Published {
                post.published_at = Some(Utc::now());
            }
        }
        post.updated_at = Utc::now();
        post.version += 1;
        self.repo.update(&post).await?;
        Ok(post)
    }

    async fn delete_post(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete(id).await
    }

    async fn list_posts(
        &self,
        params: BlogListParams,
    ) -> DomainResult<PaginatedResult<BlogPost>> {
        self.repo.list(params).await
    }

    async fn get_published_posts(
        &self,
        params: BlogListParams,
    ) -> DomainResult<PaginatedResult<BlogPost>> {
        // Filter by published status
        let params = BlogListParams {
            status: Some("published".to_string()),
            ..params
        };
        self.repo.list(params).await
    }

    async fn publish_post(&self, id: EntityId) -> DomainResult<BlogPost> {
        let mut post = self.get_post(id).await?;
        post.status = BlogPostStatus::Published;
        post.published_at = Some(Utc::now());
        post.updated_at = Utc::now();
        post.version += 1;
        self.repo.update(&post).await?;
        Ok(post)
    }

    async fn archive_post(&self, id: EntityId) -> DomainResult<BlogPost> {
        let mut post = self.get_post(id).await?;
        post.status = BlogPostStatus::Archived;
        post.updated_at = Utc::now();
        post.version += 1;
        self.repo.update(&post).await?;
        Ok(post)
    }
}
