//! Announcement Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};

/// Announcement Service
#[async_trait]
pub trait AnnouncementService: Send + Sync {
    async fn create_announcement(&self, cmd: CreateAnnouncementCommand) -> DomainResult<CourseAnnouncement>;
    async fn get_announcement(&self, id: EntityId) -> DomainResult<CourseAnnouncement>;
    async fn update_announcement(&self, id: EntityId, cmd: UpdateAnnouncementCommand) -> DomainResult<CourseAnnouncement>;
    async fn delete_announcement(&self, id: EntityId) -> DomainResult<()>;
    async fn list_announcements(&self, params: AnnouncementListParams) -> DomainResult<PaginatedResult<CourseAnnouncement>>;
    async fn publish_announcement(&self, id: EntityId) -> DomainResult<CourseAnnouncement>;
    async fn get_course_announcements(&self, course_id: EntityId) -> DomainResult<Vec<CourseAnnouncement>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAnnouncementCommand {
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAnnouncementCommand {
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_published: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnnouncementListParams {
    pub pagination: Pagination,
    pub filters: AnnouncementFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AnnouncementFilters {
    pub course_id: Option<EntityId>,
    pub is_published: Option<bool>,
    pub from_date: Option<chrono::DateTime<chrono::Utc>>,
    pub to_date: Option<chrono::DateTime<chrono::Utc>>,
}

/// Paginated result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: Pagination) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: pagination.page,
            per_page: pagination.per_page,
            total_pages,
        }
    }
}