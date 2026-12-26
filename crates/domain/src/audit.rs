//! Audit and grade entities

use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::{EntityId, GradeLetter};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// AuditLog entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: EntityId,
    pub user_id: Option<EntityId>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<EntityId>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for AuditLog {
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

impl VersionedEntity for AuditLog {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Grade entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grade {
    pub id: EntityId,
    pub student_id: EntityId,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub score: f64,
    pub letter_grade: GradeLetter,
    pub published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Grade {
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

impl VersionedEntity for Grade {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
