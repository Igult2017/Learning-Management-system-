//! Lesson Services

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

/// Lesson Service
#[async_trait]
pub trait LessonService: Send + Sync {
    async fn create_lesson(&self, cmd: CreateLessonCommand) -> DomainResult<Lesson>;
    async fn get_lesson(&self, id: EntityId) -> DomainResult<Lesson>;
    async fn get_lesson_with_content(&self, id: EntityId) -> DomainResult<LessonContent>;
    async fn update_lesson(&self, id: EntityId, cmd: UpdateLessonCommand) -> DomainResult<Lesson>;
    async fn delete_lesson(&self, id: EntityId) -> DomainResult<()>;
    async fn reorder_lessons(&self, module_id: EntityId, lesson_ids: Vec<EntityId>) -> DomainResult<()>;
    async fn publish_lesson(&self, id: EntityId) -> DomainResult<Lesson>;
    async fn get_module_lessons(&self, module_id: EntityId) -> DomainResult<Vec<Lesson>>;
    async fn complete_lesson(&self, student_id: EntityId, lesson_id: EntityId) -> DomainResult<LessonProgress>;
    async fn get_student_progress(&self, student_id: EntityId, lesson_id: EntityId) -> DomainResult<LessonProgress>;
}

/// Lesson Content Service
#[async_trait]
pub trait MaterialService: Send + Sync {
    async fn create_material(&self, cmd: CreateMaterialCommand) -> DomainResult<LearningMaterial>;
    async fn get_material(&self, id: EntityId) -> DomainResult<LearningMaterial>;
    async fn update_material(&self, id: EntityId, cmd: UpdateMaterialCommand) -> DomainResult<LearningMaterial>;
    async fn delete_material(&self, id: EntityId) -> DomainResult<()>;
    async fn get_lesson_materials(&self, lesson_id: EntityId) -> DomainResult<Vec<LearningMaterial>>;
    async fn get_course_materials(&self, course_id: EntityId) -> DomainResult<Vec<LearningMaterial>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateLessonCommand {
    pub module_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: u16,
    pub duration_minutes: Option<u16>,
    pub release_date: Option<chrono::DateTime<chrono::Utc>>,
    pub requires_completion: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateLessonCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: Option<u16>,
    pub duration_minutes: Option<u16>,
    pub release_date: Option<chrono::DateTime<chrono::Utc>>,
    pub is_published: Option<bool>,
    pub requires_completion: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateMaterialCommand {
    pub lesson_id: Option<EntityId>,
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub material_type: MaterialType,
    pub file_url: Option<String>,
    pub external_url: Option<String>,
    pub file_size: Option<u64>,
    pub mime_type: Option<String>,
    pub is_downloadable: bool,
    pub order: u16,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateMaterialCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub file_url: Option<String>,
    pub external_url: Option<String>,
    pub is_downloadable: Option<bool>,
    pub order: Option<u16>,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LessonContent {
    pub lesson: Lesson,
    pub materials: Vec<LearningMaterial>,
    pub previous_lesson: Option<EntityId>,
    pub next_lesson: Option<EntityId>,
    pub progress: Option<LessonProgress>,
}