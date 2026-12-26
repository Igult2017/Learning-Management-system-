//! Deadline and schedule entities - deadlines, extensions, reminders, events

use crate::enums::DeadlineExtensionStatus;
use crate::enums::DeadlineType;
use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Deadline entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deadline {
    pub id: EntityId,
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub deadline_type: DeadlineType,
    pub due_date: DateTime<Utc>,
    pub is_active: bool,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub max_score: Option<f64>,
    pub available_from: Option<DateTime<Utc>>,
    pub opens_at: Option<DateTime<Utc>>,
    pub reminder_schedule: Option<Vec<ReminderSchedule>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Deadline {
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

impl VersionedEntity for Deadline {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// DeadlineExtension entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineExtension {
    pub id: EntityId,
    pub deadline_id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub requested_by: EntityId,
    pub original_due_date: DateTime<Utc>,
    pub new_deadline: DateTime<Utc>,
    pub new_due_date: Option<DateTime<Utc>>,
    pub reason: Option<String>,
    pub status: DeadlineExtensionStatus,
    pub approved_by: Option<EntityId>,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for DeadlineExtension {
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

impl VersionedEntity for DeadlineExtension {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// ReminderSchedule entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderSchedule {
    pub id: EntityId,
    pub deadline_id: EntityId,
    pub reminder_time: String,
    pub notification_type: String,
    pub before_minutes: i32,
    pub is_sent: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for ReminderSchedule {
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

impl VersionedEntity for ReminderSchedule {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// AcademicEvent entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicEvent {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub event_type: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for AcademicEvent {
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

impl VersionedEntity for AcademicEvent {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// AttendanceRecord entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecord {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub date: DateTime<Utc>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for AttendanceRecord {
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

impl VersionedEntity for AttendanceRecord {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
