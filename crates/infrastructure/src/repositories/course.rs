//! Course Repository Implementation

use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use domain::value_objects::Grade;
use sqlx::PgPool;

/// Course Repository Implementation
pub struct CourseRepositoryImpl {
    pool: PgPool,
}

impl CourseRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl application::ports::CourseRepository for CourseRepositoryImpl {
    async fn create(&self, course: &Course) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO courses (id, program_id, code, name, description, credits, course_type, level, prerequisites, objectives, learning_outcomes, syllabus, status, is_active, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            "#,
            course.id.0 as uuid::Uuid,
            course.program_id.0 as uuid::Uuid,
            course.code.as_str(),
            course.name,
            course.description,
            course.credits.value() as i16,
            course.course_type as CourseType,
            course.level as CourseLevel,
            course.prerequisites.iter().map(|id| id.0 as uuid::Uuid).collect::<Vec<_>>(),
            &course.objectives,
            &course.learning_outcomes,
            course.syllabus,
            course.status as CourseStatus,
            course.is_active,
            course.created_at,
            course.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Course>> {
        let row = sqlx::query!(
            r#"
            SELECT id, program_id, code, name, description, credits, course_type, level, prerequisites, objectives, learning_outcomes, syllabus, status, is_active, created_at, updated_at
            FROM courses WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_course))
    }

    async fn get_by_code(&self, code: &CourseCode) -> DomainResult<Option<Course>> {
        let row = sqlx::query!(
            r#"
            SELECT id, program_id, code, name, description, credits, course_type, level, prerequisites, objectives, learning_outcomes, syllabus, status, is_active, created_at, updated_at
            FROM courses WHERE code = $1
            "#,
            code.as_str()
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_course))
    }

    async fn update(&self, course: &Course) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE courses SET program_id = $2, code = $3, name = $4, description = $5, credits = $6, course_type = $7, level = $8, prerequisites = $9, objectives = $10, learning_outcomes = $11, syllabus = $12, status = $13, is_active = $14, updated_at = $15
            WHERE id = $1
            "#,
            course.id.0 as uuid::Uuid,
            course.program_id.0 as uuid::Uuid,
            course.code.as_str(),
            course.name,
            course.description,
            course.credits.value() as i16,
            course.course_type as CourseType,
            course.level as CourseLevel,
            course.prerequisites.iter().map(|id| id.0 as uuid::Uuid).collect::<Vec<_>>(),
            &course.objectives,
            &course.learning_outcomes,
            course.syllabus,
            course.status as CourseStatus,
            course.is_active,
            course.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!("DELETE FROM courses WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: application::common::CourseListParams,
    ) -> DomainResult<domain::PaginatedResult<Course>> {
        let offset = params.pagination.offset() as i64;
        let limit = params.pagination.limit() as i64;

        let mut query = String::from(
            r#"
            SELECT id, program_id, code, name, description, credits, course_type, level, prerequisites, objectives, learning_outcomes, syllabus, status, is_active, created_at, updated_at
            FROM courses
            "#,
        );

        let mut conditions = Vec::new();
        let mut param_count = 0;

        if let Some(search) = &params.filters.search {
            param_count += 1;
            conditions.push(format!(
                "(name ILIKE ${} OR code ILIKE ${} OR description ILIKE ${})",
                param_count, param_count, param_count
            ));
        }
        if let Some(program_id) = &params.filters.program_id {
            param_count += 1;
            conditions.push(format!("program_id = ${}", param_count));
        }
        if let Some(department_id) = &params.filters.department_id {
            param_count += 1;
            conditions.push(format!(
                "program_id IN (SELECT id FROM programs WHERE department_id = ${})",
                param_count
            ));
        }
        if let Some(status) = &params.filters.status {
            param_count += 1;
            conditions.push(format!("status = ${}", param_count));
        }
        if let Some(course_type) = &params.filters.course_type {
            param_count += 1;
            conditions.push(format!("course_type = ${}", param_count));
        }
        if let Some(level) = &params.filters.level {
            param_count += 1;
            conditions.push(format!("level = ${}", param_count));
        }
        if let Some(is_active) = &params.filters.is_active {
            param_count += 1;
            conditions.push(format!("is_active = ${}", param_count));
        }

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Course> = rows.into_iter().map(map_row_to_course).collect();

        let total = sqlx::query_scalar::<_, i64>(&format!(
            "SELECT COUNT(*) FROM courses {}",
            if conditions.is_empty() {
                ""
            } else {
                &format!("WHERE {}", conditions.join(" AND "))
            }
        ))
        .fetch_one(&self.pool)
        .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.pagination,
        ))
    }

    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<domain::CourseDetails>> {
        let course = self.get_by_id(id).await?;
        if let Some(course) = course {
            let modules = self.get_modules_by_course(id).await?;
            let prerequisites = self.get_prerequisites(id).await?;
            let lecturers = self.get_assignments(id).await?;

            Ok(Some(domain::CourseDetails {
                course,
                modules,
                prerequisites,
                lecturers,
            }))
        } else {
            Ok(None)
        }
    }

    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Course>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, program_id, code, name, description, credits, course_type, level, prerequisites, objectives, learning_outcomes, syllabus, status, is_active, created_at, updated_at
            FROM courses WHERE program_id = $1 ORDER BY code
            "#,
            program_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_course).collect())
    }

    async fn get_published(&self) -> DomainResult<Vec<Course>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, program_id, code, name, description, credits, course_type, level, prerequisites, objectives, learning_outcomes, syllabus, status, is_active, created_at, updated_at
            FROM courses WHERE status = 'published' AND is_active = true ORDER BY name
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_course).collect())
    }
}

impl CourseRepositoryImpl {
    async fn get_modules_by_course(&self, course_id: EntityId) -> DomainResult<Vec<CourseModule>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, course_id, title, description, order_index, release_date, is_published, created_at, updated_at
            FROM course_modules WHERE course_id = $1 ORDER BY order_index
            "#,
            course_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_module).collect())
    }

    async fn get_prerequisites(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CoursePrerequisite>> {
        let rows = sqlx::query!(
            r#"
            SELECT course_id, prerequisite_id, is_mandatory, minimum_grade
            FROM course_prerequisites WHERE course_id = $1
            "#,
            course_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| CoursePrerequisite {
                course_id: EntityId::from(uuid::Uuid::from_bytes(
                    row.get::<uuid::Uuid, _>("course_id").into_bytes(),
                )),
                prerequisite_id: EntityId::from(uuid::Uuid::from_bytes(
                    row.get::<uuid::Uuid, _>("prerequisite_id").into_bytes(),
                )),
                is_mandatory: row.get("is_mandatory"),
                minimum_grade: row
                    .get::<Option<String>, _>("minimum_grade")
                    .and_then(|g| GradeLetter::from_str(&g).ok())
                    .map(|l| Grade::new(l, 0)),
            })
            .collect())
    }

    async fn get_assignments(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<LecturerCourseAssignment>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, lecturer_id, course_id, semester_id, role, assigned_at, created_at, updated_at
            FROM lecturer_course_assignments WHERE course_id = $1
            "#,
            course_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(map_row_to_lecturer_course_assignment)
            .collect())
    }
}

fn map_row_to_course(row: sqlx::postgres::PgRow) -> Course {
    Course {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        program_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("program_id").into_bytes(),
        )),
        code: CourseCode::new(row.get("code")).unwrap(),
        name: row.get("name"),
        description: row.get("description"),
        credits: CreditHours::new(row.get::<i16, _>("credits") as u8).unwrap(),
        course_type: row.get("course_type"),
        level: row.get("level"),
        prerequisites: row
            .get::<Vec<uuid::Uuid>, _>("prerequisites")
            .into_iter()
            .map(EntityId::from)
            .collect(),
        objectives: row.get("objectives"),
        learning_outcomes: row.get("learning_outcomes"),
        syllabus: row.get("syllabus"),
        status: row.get("status"),
        is_active: row.get("is_active"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn map_row_to_module(row: sqlx::postgres::PgRow) -> CourseModule {
    CourseModule {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        course_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("course_id").into_bytes(),
        )),
        title: row.get("title"),
        description: row.get("description"),
        order: row.get::<i16, _>("order_index") as u16,
        release_date: row.get("release_date"),
        is_published: row.get("is_published"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn map_row_to_lecturer_course_assignment(row: sqlx::postgres::PgRow) -> LecturerCourseAssignment {
    LecturerCourseAssignment {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        lecturer_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("lecturer_id").into_bytes(),
        )),
        course_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("course_id").into_bytes(),
        )),
        semester_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("semester_id").into_bytes(),
        )),
        role: row.get("role"),
        assigned_at: row.get("assigned_at"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}
