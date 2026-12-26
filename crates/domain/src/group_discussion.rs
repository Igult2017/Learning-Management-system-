//! Group/teamwork entities for collaborative learning

use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Group entity - represents a team or group of students for collaborative work
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub id: EntityId,
    pub course_id: EntityId,
    pub lesson_id: Option<EntityId>,
    pub name: String,
    pub description: Option<String>,
    pub max_members: u32,
    pub is_auto_enroll: bool,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Group {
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

impl VersionedEntity for Group {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// GroupMember entity - represents a student's membership in a group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMember {
    pub id: EntityId,
    pub group_id: EntityId,
    pub student_id: EntityId,
    pub role: GroupMemberRole,
    pub joined_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for GroupMember {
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

impl VersionedEntity for GroupMember {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Group member role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupMemberRole {
    Member,
    Leader,
    Moderator,
}

/// GroupDiscussion entity - represents a discussion within a group
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupDiscussion {
    pub id: EntityId,
    pub group_id: EntityId,
    pub lesson_id: Option<EntityId>,
    pub title: String,
    pub description: Option<String>,
    pub is_enabled: bool,
    pub max_replies_per_student: Option<u32>,
    pub allow_edit_before_deadline: bool,
    pub lock_after_deadline: bool,
    pub deadline: Option<DateTime<Utc>>,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for GroupDiscussion {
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

impl VersionedEntity for GroupDiscussion {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// GroupDiscussionPost entity - represents a post in a group discussion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupDiscussionPost {
    pub id: EntityId,
    pub discussion_id: EntityId,
    pub author_id: EntityId,
    pub parent_id: Option<EntityId>,
    pub content: String,
    pub is_edited: bool,
    pub edited_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for GroupDiscussionPost {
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

impl VersionedEntity for GroupDiscussionPost {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// LatePenalty entity - represents penalty settings for late assignments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatePenalty {
    pub id: EntityId,
    pub course_id: EntityId,
    pub assignment_id: Option<EntityId>,
    pub penalty_type: LatePenaltyType,
    pub penalty_value: f64,
    pub max_penalty_percent: Option<f64>,
    pub grace_period_hours: Option<u32>,
    pub is_enabled: bool,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for LatePenalty {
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

impl VersionedEntity for LatePenalty {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Late penalty type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LatePenaltyType {
    PointsPerDay,
    PercentagePerDay,
    FlatAmount,
}

/// DiscussionSettings entity - global discussion settings for a course
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionSettings {
    pub id: EntityId,
    pub course_id: EntityId,
    pub lesson_id: Option<EntityId>,
    pub allow_student_edit: bool,
    pub edit_deadline_hours: Option<u32>,
    pub max_replies_per_student: Option<u32>,
    pub auto_lock_after_deadline: bool,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for DiscussionSettings {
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

impl VersionedEntity for DiscussionSettings {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
