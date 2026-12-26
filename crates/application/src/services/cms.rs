//! Course, Lesson, Module, and Material service implementations

use crate::common::{
    AssignmentRole, CourseAnnouncement, CourseDetails, CourseEnrollment, CourseFilters,
    CourseListParams, CourseModule, EnrollmentStatus, EntityId, LearningMaterial,
    LecturerCourseAssignment, Lesson, LessonContent, LessonProgress, LessonWithContent,
    MaterialType, PaginatedResult, Pagination, Sort,
};
use crate::ports::{
    AssignmentRepository, CourseModuleRepository, CourseRepository, LessonRepository,
    LearningMaterialRepository,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::{
    Course, CourseCode, CourseLevel, CourseStatus, CourseType, CreditHours, EntityId,
};

/*----------------------------------------------------------------------
 * Course Service Implementation
 *---------------------------------------------------------------------*/

pub struct CourseServiceImpl {
    repo: Arc<dyn CourseRepository>,
}

impl CourseServiceImpl {
    pub fn new(repo: Arc<dyn CourseRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl CourseService for CourseServiceImpl {
    async fn create_course(&self, cmd: CreateCourseCommand) -> DomainResult<Course> {
        let course = Course {
            id: EntityId::new(),
            code: cmd.code.clone(),
            name: cmd.name.clone(),
            title: cmd.name.clone(),
            description: cmd.description,
            credits: cmd.credits,
            program_id: cmd.program_id,
            department_id: None,
            status: CourseStatus::Draft.to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };
        self.repo.create(&course).await?;
        Ok(course)
    }

    async fn get_course(&self, id: EntityId) -> DomainResult<Course> {
        self.repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound(format!("Course {id} not found")))
    }

    async fn get_course_with_details(&self, id: EntityId) -> DomainResult<CourseDetails> {
        let course = self.get_course(id).await?;
        Ok(CourseDetails {
            id: course.id,
            code: course.code,
            name: course.name,
            title: course.title,
            description: course.description,
            credits: course.credits,
            program_id: course.program_id,
            department_id: course.department_id,
            status: course.status,
            created_at: course.created_at,
            updated_at: course.updated_at,
            version: course.version,
            students: vec![],
            modules: vec![],
        })
    }

    async fn update_course(&self, id: EntityId, cmd: UpdateCourseCommand) -> DomainResult<Course> {
        let mut course = self.get_course(id).await?;
        if let Some(code) = cmd.code {
            course.code = code;
        }
        if let Some(name) = cmd.name {
            course.name = name.clone();
            course.title = name;
        }
        if let Some(description) = cmd.description {
            course.description = description;
        }
        if let Some(credits) = cmd.credits {
            course.credits = credits;
        }
        if let Some(course_type) = cmd.course_type {
            // course_type is stored separately or mapped
        }
        if let Some(level) = cmd.level {
            // level mapping
        }
        course.updated_at = Utc::now();
        course.version += 1;
        self.repo.update(&course).await?;
        Ok(course)
    }

    async fn delete_course(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete(id).await
    }

    async fn list_courses(&self, params: CourseListParams) -> DomainResult<PaginatedResult<Course>> {
        self.repo.list(params).await
    }

    async fn publish_course(&self, id: EntityId) -> DomainResult<Course> {
        let mut course = self.get_course(id).await?;
        course.status = CourseStatus::Published.to_string();
        course.updated_at = Utc::now();
        course.version += 1;
        self.repo.update(&course).await?;
        Ok(course)
    }

    async fn archive_course(&self, id: EntityId) -> DomainResult<Course> {
        let mut course = self.get_course(id).await?;
        course.status = CourseStatus::Archived.to_string();
        course.updated_at = Utc::now();
        course.version += 1;
        self.repo.update(&course).await?;
        Ok(course)
    }

    async fn assign_lecturer(
        &self,
        cmd: AssignLecturerCommand,
    ) -> DomainResult<LecturerCourseAssignment> {
        // This would use a separate repository
        Err(DomainError::NotImplemented(
            "Lecturer assignment not yet implemented".into(),
        ))
    }

    async fn unassign_lecturer(&self, assignment_id: EntityId) -> DomainResult<()> {
        Err(DomainError::NotImplemented(
            "Lecturer unassignment not yet implemented".into(),
        ))
    }

    async fn get_course_assignments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<LecturerCourseAssignment>> {
        Err(DomainError::NotImplemented(
            "Course lecturer assignments not yet implemented".into(),
        ))
    }

    async fn get_student_courses(
        &self,
        student_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        Err(DomainError::NotImplemented(
            "Student course enrollment not yet implemented".into(),
        ))
    }
}

/*----------------------------------------------------------------------
 * Lesson Service Implementation
 *---------------------------------------------------------------------*/

pub struct LessonServiceImpl {
    repo: Arc<dyn LessonRepository>,
}

impl LessonServiceImpl {
    pub fn new(repo: Arc<dyn LessonRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl LessonService for LessonServiceImpl {
    async fn create_lesson(&self, cmd: CreateLessonCommand) -> DomainResult<Lesson> {
        let lesson = Lesson {
            id: EntityId::new(),
            module_id: cmd.module_id,
            title: cmd.title,
            description: cmd.description,
            content: cmd.content,
            order: cmd.order,
            duration_minutes: cmd.duration_minutes,
            release_date: cmd.release_date,
            requires_completion: cmd.requires_completion,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };
        self.repo.create(&lesson).await?;
        Ok(lesson)
    }

    async fn get_lesson(&self, id: EntityId) -> DomainResult<Lesson> {
        self.repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound(format!("Lesson {id} not found")))
    }

    async fn get_lesson_with_content(&self, id: EntityId) -> DomainResult<LessonContent> {
        let lesson = self.get_lesson(id).await?;
        Ok(LessonContent {
            id: lesson.id,
            module_id: lesson.module_id,
            title: lesson.title,
            content: lesson.content,
            order: lesson.order,
            duration_minutes: lesson.duration_minutes,
            release_date: lesson.release_date,
            requires_completion: lesson.requires_completion,
            created_at: lesson.created_at,
            updated_at: lesson.updated_at,
            version: lesson.version,
        })
    }

    async fn update_lesson(
        &self,
        id: EntityId,
        cmd: UpdateLessonCommand,
    ) -> DomainResult<Lesson> {
        let mut lesson = self.get_lesson(id).await?;
        if let Some(title) = cmd.title {
            lesson.title = title;
        }
        if let Some(description) = cmd.description {
            lesson.description = description;
        }
        if let Some(content) = cmd.content {
            lesson.content = content;
        }
        if let Some(order) = cmd.order {
            lesson.order = order;
        }
        if let Some(duration_minutes) = cmd.duration_minutes {
            lesson.duration_minutes = duration_minutes;
        }
        if let Some(release_date) = cmd.release_date {
            lesson.release_date = release_date;
        }
        if let Some(is_published) = cmd.is_published {
            // Handle published status
        }
        if let Some(requires_completion) = cmd.requires_completion {
            lesson.requires_completion = requires_completion;
        }
        lesson.updated_at = Utc::now();
        lesson.version += 1;
        self.repo.update(&lesson).await?;
        Ok(lesson)
    }

    async fn delete_lesson(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete(id).await
    }

    async fn reorder_lessons(
        &self,
        module_id: EntityId,
        lesson_ids: Vec<EntityId>,
    ) -> DomainResult<()> {
        for (index, lesson_id) in lesson_ids.iter().enumerate() {
            let mut lesson = self.get_lesson(*lesson_id).await?;
            lesson.order = index as u16;
            self.repo.update(&lesson).await?;
        }
        Ok(())
    }

    async fn publish_lesson(&self, id: EntityId) -> DomainResult<Lesson> {
        let mut lesson = self.get_lesson(id).await?;
        lesson.updated_at = Utc::now();
        lesson.version += 1;
        self.repo.update(&lesson).await?;
        Ok(lesson)
    }

    async fn get_module_lessons(&self, module_id: EntityId) -> DomainResult<Vec<Lesson>> {
        // The repository may not have this method yet; implement basic version
        Err(DomainError::NotImplemented(
            "get_module_lessons not yet implemented".into(),
        ))
    }

    async fn complete_lesson(
        &self,
        student_id: EntityId,
        lesson_id: EntityId,
    ) -> DomainResult<LessonProgress> {
        Err(DomainError::NotImplemented(
            "Lesson completion not yet implemented".into(),
        ))
    }

    async fn get_student_progress(
        &self,
        student_id: EntityId,
        lesson_id: EntityId,
    ) -> DomainResult<LessonProgress> {
        Err(DomainError::NotImplemented(
            "Student progress not yet implemented".into(),
        ))
    }
}

/*----------------------------------------------------------------------
 * Material Service Implementation
 *---------------------------------------------------------------------*/

pub struct MaterialServiceImpl {
    repo: Arc<dyn LearningMaterialRepository>,
}

impl MaterialServiceImpl {
    pub fn new(repo: Arc<dyn LearningMaterialRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl MaterialService for MaterialServiceImpl {
    async fn create_material(&self, cmd: CreateMaterialCommand) -> DomainResult<LearningMaterial> {
        let material = LearningMaterial {
            id: EntityId::new(),
            lesson_id: cmd.lesson_id,
            course_id: cmd.course_id,
            title: cmd.title,
            description: cmd.description,
            material_type: cmd.material_type,
            file_url: cmd.file_url,
            external_url: cmd.external_url,
            file_size: cmd.file_size,
            mime_type: cmd.mime_type,
            is_downloadable: cmd.is_downloadable,
            order: cmd.order,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };
        self.repo.create(&material).await?;
        Ok(material)
    }

    async fn get_material(&self, id: EntityId) -> DomainResult<LearningMaterial> {
        self.repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound(format!("Material {id} not found")))
    }

    async fn update_material(
        &self,
        id: EntityId,
        cmd: UpdateMaterialCommand,
    ) -> DomainResult<LearningMaterial> {
        let mut material = self.get_material(id).await?;
        if let Some(title) = cmd.title {
            material.title = title;
        }
        if let Some(description) = cmd.description {
            material.description = description;
        }
        if let Some(file_url) = cmd.file_url {
            material.file_url = file_url;
        }
        if let Some(external_url) = cmd.external_url {
            material.external_url = external_url;
        }
        if let Some(is_downloadable) = cmd.is_downloadable {
            material.is_downloadable = is_downloadable;
        }
        if let Some(order) = cmd.order {
            material.order = order;
        }
        material.updated_at = Utc::now();
        material.version += 1;
        self.repo.update(&material).await?;
        Ok(material)
    }

    async fn delete_material(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete(id).await
    }

    async fn get_lesson_materials(
        &self,
        lesson_id: EntityId,
    ) -> DomainResult<Vec<LearningMaterial>> {
        self.repo.get_lesson_materials(lesson_id).await
    }

    async fn get_course_materials(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<LearningMaterial>> {
        self.repo.get_course_materials(course_id).await
    }
}

/*----------------------------------------------------------------------
 * Module Service Implementation
 *---------------------------------------------------------------------*/

pub struct ModuleServiceImpl {
    repo: Arc<dyn CourseModuleRepository>,
}

impl ModuleServiceImpl {
    pub fn new(repo: Arc<dyn CourseModuleRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl ModuleService for ModuleServiceImpl {
    async fn create_module(&self, cmd: CreateModuleCommand) -> DomainResult<CourseModule> {
        let module = CourseModule {
            id: EntityId::new(),
            course_id: cmd.course_id,
            title: cmd.title,
            description: cmd.description,
            order: cmd.order,
            release_date: cmd.release_date,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };
        self.repo.create(&module).await?;
        Ok(module)
    }

    async fn get_module(&self, id: EntityId) -> DomainResult<CourseModule> {
        self.repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound(format!("Module {id} not found")))
    }

    async fn update_module(
        &self,
        id: EntityId,
        cmd: UpdateModuleCommand,
    ) -> DomainResult<CourseModule> {
        let mut module = self.get_module(id).await?;
        if let Some(title) = cmd.title {
            module.title = title;
        }
        if let Some(description) = cmd.description {
            module.description = description;
        }
        if let Some(order) = cmd.order {
            module.order = order;
        }
        if let Some(release_date) = cmd.release_date {
            module.release_date = release_date;
        }
        if let Some(is_published) = cmd.is_published {
            // Handle published status
        }
        module.updated_at = Utc::now();
        module.version += 1;
        self.repo.update(&module).await?;
        Ok(module)
    }

    async fn delete_module(&self, id: EntityId) -> DomainResult<()> {
        self.repo.delete(id).await
    }

    async fn reorder_modules(
        &self,
        course_id: EntityId,
        module_ids: Vec<EntityId>,
    ) -> DomainResult<()> {
        for (index, module_id) in module_ids.iter().enumerate() {
            let mut module = self.get_module(*module_id).await?;
            module.order = index as u16;
            self.repo.update(&module).await?;
        }
        Ok(())
    }

    async fn publish_module(&self, id: EntityId) -> DomainResult<CourseModule> {
        let mut module = self.get_module(id).await?;
        module.updated_at = Utc::now();
        module.version += 1;
        self.repo.update(&module).await?;
        Ok(module)
    }

    async fn get_course_modules(&self, course_id: EntityId) -> DomainResult<Vec<CourseModule>> {
        self.repo.get_by_course(course_id).await
    }
}
