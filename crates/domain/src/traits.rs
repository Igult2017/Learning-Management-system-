//! Core entity traits

use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};

/// Core entity trait
pub trait Entity {
    fn id(&self) -> EntityId;
    fn created_at(&self) -> DateTime<Utc>;
    fn updated_at(&self) -> DateTime<Utc>;
}

/// Versioned entity trait for optimistic concurrency control
pub trait VersionedEntity: Entity {
    fn version(&self) -> i64;
    fn increment_version(&mut self);
}
