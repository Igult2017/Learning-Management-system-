//! Instructor Blog Service

use crate::common::{
    InstructorBlogPost, InstructorBlogListParams, PaginatedResult, Pagination, EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use uuid::Uuid;

/// Instructor Blog Service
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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct InstructorBlogListParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub status: Option<String>,
}

impl Default for InstructorBlogListParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(20),
            status: None,
        }
    }
}