//! Announcement Services

use crate::common::{
    AnnouncementFilters, AnnouncementListParams, CourseAnnouncement, EntityId, PaginatedResult,
    Pagination, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Announcement Service
#[async_trait]
pub trait AnnouncementService: Send + Sync {
    async fn create_announcement(
        &self,
        cmd: CreateAnnouncementCommand,
    ) -> DomainResult<CourseAnnouncement>;
    async fn get_announcement(&self, id: EntityId) -> DomainResult<CourseAnnouncement>;
    async fn update_announcement(
        &self,
        id: EntityId,
        cmd: UpdateAnnouncementCommand,
    ) -> DomainResult<CourseAnnouncement>;
    async fn delete_announcement(&self, id: EntityId) -> DomainResult<()>;
    async fn list_announcements(
        &self,
        params: AnnouncementListParams,
    ) -> DomainResult<PaginatedResult<CourseAnnouncement>>;
    async fn publish_announcement(&self, id: EntityId) -> DomainResult<CourseAnnouncement>;
    async fn get_course_announcements(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseAnnouncement>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateAnnouncementCommand {
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: String,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateAnnouncementCommand {
    pub title: Option<String>,
    pub content: Option<String>,
    pub is_published: Option<bool>,
}
