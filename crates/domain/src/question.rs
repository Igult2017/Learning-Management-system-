//! Question bank entities - standalone questions and question banks

use crate::enums::QuestionDifficulty;
use crate::enums::QuestionType;
use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Question entity - a standalone question that can be reused across courses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: EntityId,
    pub instructor_id: EntityId,
    pub course_id: Option<EntityId>,
    pub title: String,
    pub question_text: String,
    pub question_type: QuestionType,
    pub difficulty: QuestionDifficulty,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub explanation: Option<String>,
    pub points: u32,
    pub tags: Option<Vec<String>>,
    pub is_active: bool,
    pub is_public: bool,
    pub usage_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Question {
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

impl VersionedEntity for Question {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// QuestionBank entity - a collection/category of questions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionBank {
    pub id: EntityId,
    pub instructor_id: EntityId,
    pub course_id: Option<EntityId>,
    pub name: String,
    pub description: Option<String>,
    pub is_public: bool,
    pub question_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for QuestionBank {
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

impl VersionedEntity for QuestionBank {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// QuestionBankQuestion entity - links a question to a question bank
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionBankQuestion {
    pub id: EntityId,
    pub question_bank_id: EntityId,
    pub question_id: EntityId,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for QuestionBankQuestion {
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

impl VersionedEntity for QuestionBankQuestion {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
