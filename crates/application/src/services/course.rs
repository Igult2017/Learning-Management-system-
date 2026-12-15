//! Course and Learning Management Services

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

/// Course Service
#[async_trait]
pub trait CourseService: Send + Sync {
    async fn create_course(&self, cmd: CreateCourseCommand) -> DomainResult<Course>;
    async fn get_course(&self, id: EntityId) -> DomainResult<Course>;
    async fn get_course_with_details(&self, id: EntityId) -> DomainResult<CourseDetails>;
    async fn update_course(&self, id: EntityId, cmd: UpdateCourseCommand) -> DomainResult<Course>;
    async fn delete_course(&self, id: EntityId) -> DomainResult<()>;
    async fn list_courses(&self, params: CourseListParams) -> DomainResult<PaginatedResult<Course>>;
    async fn publish_course(&self, id: EntityId) -> DomainResult<Course>;
    async fn archive_course(&self, id: EntityId) -> DomainResult<Course>;
    async fn assign_lecturer(&self, cmd: AssignLecturerCommand) -> DomainResult<LecturerCourseAssignment>;
    async fn unassign_lecturer(&self, assignment_id: EntityId) -> DomainResult<()>;
    async fn get_course_assignments(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<Vec<LecturerCourseAssignment>>;
    async fn get_student_courses(&self, student_id: EntityId, semester_id: EntityId) -> DomainResult<Vec<CourseEnrollment>>;
}

/// Course Module Service
#[async_trait]
pub trait ModuleService: Send + Sync {
    async fn create_module(&self, cmd: CreateModuleCommand) -> DomainResult<CourseModule>;
    async fn get_module(&self, id: EntityId) -> DomainResult<CourseModule>;
    async fn update_module(&self, id: EntityId, cmd: UpdateModuleCommand) -> DomainResult<CourseModule>;
    async fn delete_module(&self, id: EntityId) -> DomainResult<()>;
    async fn reorder_modules(&self, course_id: EntityId, module_ids: Vec<EntityId>) -> DomainResult<()>;
    async fn publish_module(&self, id: EntityId) -> DomainResult<CourseModule>;
    async fn get_course_modules(&self, course_id: EntityId) -> DomainResult<Vec<CourseModule>>;
}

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

/// Learning Material Service
#[async_trait]
pub trait MaterialService: Send + Sync {
    async fn create_material(&self, cmd: CreateMaterialCommand) -> DomainResult<LearningMaterial>;
    async fn get_material(&self, id: EntityId) -> DomainResult<LearningMaterial>;
    async fn update_material(&self, id: EntityId, cmd: UpdateMaterialCommand) -> DomainResult<LearningMaterial>;
    async fn delete_material(&self, id: EntityId) -> DomainResult<()>;
    async fn get_lesson_materials(&self, lesson_id: EntityId) -> DomainResult<Vec<LearningMaterial>>;
    async fn get_course_materials(&self, course_id: EntityId) -> DomainResult<Vec<LearningMaterial>>;
}

/// Course Announcement Service
#[async_trait]
pub trait AnnouncementService: Send + Sync {
    async fn create_announcement(&self, cmd: CreateAnnouncementCommand) -> DomainResult<CourseAnnouncement>;
    async fn get_announcement(&self, id: EntityId) -> DomainResult<CourseAnnouncement>;
    async fn update_announcement(&self, id: EntityId, cmd: UpdateAnnouncementCommand) -> DomainResult<CourseAnnouncement>;
    async fn delete_announcement(&self, id: EntityId) -> DomainResult<()>;
    async fn publish_announcement(&self, id: EntityId) -> DomainResult<CourseAnnouncement>;
    async fn get_course_announcements(&self, course_id: EntityId) -> DomainResult<Vec<CourseAnnouncement>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateCourseCommand {
    pub program_id: EntityId,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub credits: u8,
    pub course_type: CourseType,
    pub level: CourseLevel,
    pub prerequisites: Vec<EntityId>,
    pub objectives: Vec<String>,
    pub learning_outcomes: Vec<String>,
    pub syllabus: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateCourseCommand {
    pub code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub credits: Option<u8>,
    pub course_type: Option<CourseType>,
    pub level: Option<CourseLevel>,
    pub prerequisites: Option<Vec<EntityId>>,
    pub objectives: Option<Vec<String>>,
    pub learning_outcomes: Option<Vec<String>>,
    pub syllabus: Option<String>,
    pub status: Option<CourseStatus>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CourseListParams {
    pub pagination: Pagination,
    pub filters: CourseFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CourseFilters {
    pub search: Option<String>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub status: Option<CourseStatus>,
    pub course_type: Option<CourseType>,
    pub level: Option<CourseLevel>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AssignLecturerCommand {
    pub lecturer_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub role: AssignmentRole,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateModuleCommand {
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub order: u16,
    pub release_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateModuleCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub order: Option<u16>,
    pub release_date: Option<DateTime<Utc>>,
    pub is_published: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateLessonCommand {
    pub module_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: u16,
    pub duration_minutes: Option<u16>,
    pub release_date: Option<DateTime<Utc>>,
    pub requires_completion: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateLessonCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: Option<u16>,
    pub duration_minutes: Option<u16>,
    pub release_date: Option<DateTime<Utc>>,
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

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CourseDetails {
    pub course: Course,
    pub modules: Vec<ModuleWithLessons>,
    pub lecturers: Vec<LecturerCourseAssignment>,
    pub enrollment_count: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ModuleWithLessons {
    pub module: CourseModule,
    pub lessons: Vec<Lesson>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LessonContent {
    pub lesson: Lesson,
    pub materials: Vec<LearningMaterial>,
    pub previous_lesson: Option<EntityId>,
    pub next_lesson: Option<EntityId>,
    pub progress: Option<LessonProgress>,
}