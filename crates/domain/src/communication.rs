//! Communication entities - notifications, announcements, discussions

use crate::enums::ReactionType;
use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Notification entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: EntityId,
    pub user_id: EntityId,
    pub notification_type: String,
    pub title: String,
    pub message: String,
    pub is_read: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub reference_id: Option<String>,
    pub reference_type: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Notification {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Notification {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseAnnouncement entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseAnnouncement {
    pub id: EntityId,
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: String,
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseAnnouncement {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseAnnouncement {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// DiscussionThread entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionThread {
    pub id: EntityId,
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: Option<String>,
    pub is_pinned: bool,
    pub is_locked: bool,
    pub is_resolved: bool,
    pub is_anonymous_allowed: bool,
    pub view_count: u32,
    pub reply_count: u32,
    pub last_post_at: Option<DateTime<Utc>>,
    pub last_post_by: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for DiscussionThread {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for DiscussionThread {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// DiscussionPost entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionPost {
    pub id: EntityId,
    pub thread_id: EntityId,
    pub author_id: EntityId,
    pub content: String,
    pub parent_id: Option<EntityId>,
    pub is_edited: bool,
    pub edited_at: Option<DateTime<Utc>>,
    pub like_count: u32,
    pub reply_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for DiscussionPost {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for DiscussionPost {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// DiscussionReaction entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionReaction {
    pub id: EntityId,
    pub post_id: EntityId,
    pub user_id: EntityId,
    pub reaction_type: ReactionType,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for DiscussionReaction {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for DiscussionReaction {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
