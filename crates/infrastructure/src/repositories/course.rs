//! Course Repository Implementation

use application::common::CourseListParams;
use application::ports::{CourseDetails, CourseRepository};
use async_trait::async_trait;
use domain::{
    entities::Course,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

#[derive(Clone)]
pub struct CourseRepositoryImpl {
    pool: PgPool,
}

impl CourseRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CourseRepository for CourseRepositoryImpl {
    async fn create(&self, course: &Course) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO courses (id, code, name, title, description, credits, program_id, department_id, status, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(uuid::Uuid::from_bytes(course.id.0.to_bytes()))
        .bind(&course.code)
        .bind(&course.name)
        .bind(&course.title)
        .bind(&course.description)
        .bind(course.credits as i16)
        .bind(course.program_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(course.department_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(&course.status)
        .bind(course.created_at)
        .bind(course.updated_at)
        .bind(course.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Course>> {
        let row = sqlx::query(
            "SELECT id, code, name, title, description, credits, program_id, department_id, status, created_at, updated_at, version
             FROM courses WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_course))
    }

    async fn get_by_code(&self, code: &CourseCode) -> DomainResult<Option<Course>> {
        let row = sqlx::query(
            "SELECT id, code, name, title, description, credits, program_id, department_id, status, created_at, updated_at, version
             FROM courses WHERE code = $1",
        )
        .bind(code.as_str())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_course))
    }

    async fn update(&self, course: &Course) -> DomainResult<()> {
        sqlx::query(
            "UPDATE courses SET code = $2, name = $3, title = $4, description = $5, credits = $6,
             program_id = $7, department_id = $8, status = $9, updated_at = $10, version = $11 WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(course.id.0.to_bytes()))
        .bind(&course.code)
        .bind(&course.name)
        .bind(&course.title)
        .bind(&course.description)
        .bind(course.credits as i16)
        .bind(course.program_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(course.department_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(&course.status)
        .bind(course.updated_at)
        .bind(course.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM courses WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: CourseListParams,
    ) -> DomainResult<domain::PaginatedResult<Course>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, code, name, title, description, credits, program_id, department_id, status, created_at, updated_at, version
             FROM courses",
        );

        query.push_str(" ORDER BY code");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Course> = rows.into_iter().map(map_row_to_course).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM courses")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_with_details(
        &self,
        id: EntityId,
    ) -> DomainResult<Option<application::ports::CourseDetails>> {
        let course = self.get_by_id(id).await?;
        if let Some(course) = course {
            Ok(Some(application::ports::CourseDetails {
                course,
                modules: vec![],
                prerequisites: vec![],
                lecturers: vec![],
            }))
        } else {
            Ok(None)
        }
    }

    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Course>> {
        let rows = sqlx::query(
            "SELECT id, code, name, title, description, credits, program_id, department_id, status, created_at, updated_at, version
             FROM courses WHERE program_id = $1 ORDER BY code",
        )
        .bind(uuid::Uuid::from_bytes(program_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_course).collect())
    }

    async fn get_published(&self) -> DomainResult<Vec<Course>> {
        let rows = sqlx::query(
            "SELECT id, code, name, title, description, credits, program_id, department_id, status, created_at, updated_at, version
             FROM courses WHERE status = 'published' ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_course).collect())
    }
}

fn map_row_to_course(row: sqlx::postgres::PgRow) -> Course {
    Course {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        code: row.get("code"),
        name: row.get("name"),
        title: row.get("title"),
        description: row.get("description"),
        credits: row.get::<i16, _>("credits") as u8,
        program_id: row
            .get::<Option<uuid::Uuid>, _>("program_id")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        department_id: row
            .get::<Option<uuid::Uuid>, _>("department_id")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
