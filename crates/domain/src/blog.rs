//! Blog/CMS entities for institutional blog posts

use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use strum::{AsRefStr, Display, EnumIter, EnumString};

/// Blog post status
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumString,
    AsRefStr,
)]
#[strum(serialize_all = "snake_case")]
pub enum BlogPostStatus {
    Draft,
    Published,
    Archived,
}

/// Blog post entity - institutional blog/CMS posts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogPost {
    pub id: EntityId,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub featured_image: Option<String>,
    pub author_id: EntityId,
    pub author_name: String,
    pub status: BlogPostStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl BlogPost {
    pub fn new(
        title: String,
        slug: String,
        content: String,
        excerpt: Option<String>,
        author_id: EntityId,
        author_name: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new(),
            title,
            slug,
            content,
            excerpt,
            featured_image: None,
            author_id,
            author_name,
            status: BlogPostStatus::Draft,
            published_at: None,
            created_at: now,
            updated_at: now,
            version: 1,
        }
    }

    pub fn publish(mut self) -> Self {
        self.status = BlogPostStatus::Published;
        self.published_at = Some(Utc::now());
        self.updated_at = Utc::now();
        self.version += 1;
        self
    }

    pub fn archive(mut self) -> Self {
        self.status = BlogPostStatus::Archived;
        self.updated_at = Utc::now();
        self.version += 1;
        self
    }
}

impl Entity for BlogPost {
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

impl VersionedEntity for BlogPost {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
