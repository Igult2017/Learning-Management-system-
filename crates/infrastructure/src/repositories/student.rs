//! Student Repository Implementation

use application::common::StudentListParams;
use application::ports::StudentRepository;
use async_trait::async_trait;
use domain::{
    entities::*,
    enums::AcademicStanding,
    errors::{DomainError, DomainResult},
    value_objects::{EntityId, RegistrationNumber},
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

#[derive(Clone)]
pub struct StudentRepositoryImpl {
    pool: PgPool,
}

impl StudentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl StudentRepository for StudentRepositoryImpl {
    async fn create(&self, student: &Student) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO students (id, user_id, registration_number, academic_standing, program_id, semester_id, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(uuid::Uuid::from_bytes(student.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(student.user_id.0.to_bytes()))
        .bind(&student.registration_number)
        .bind(student.academic_standing.as_ref())
        .bind(student.program_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(student.semester_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(student.created_at)
        .bind(student.updated_at)
        .bind(student.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Student>> {
        let row = sqlx::query(
            "SELECT id, user_id, registration_number, academic_standing, program_id, semester_id, created_at, updated_at, version
             FROM students WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_student))
    }

    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Student>> {
        let row = sqlx::query(
            "SELECT id, user_id, registration_number, academic_standing, program_id, semester_id, created_at, updated_at, version
             FROM students WHERE user_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(user_id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_student))
    }

    async fn get_by_registration(
        &self,
        reg_number: &RegistrationNumber,
    ) -> DomainResult<Option<Student>> {
        let row = sqlx::query(
            "SELECT id, user_id, registration_number, academic_standing, program_id, semester_id, created_at, updated_at, version
             FROM students WHERE registration_number = $1",
        )
        .bind(reg_number.as_str())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_student))
    }

    async fn update(&self, student: &Student) -> DomainResult<()> {
        sqlx::query(
            "UPDATE students SET user_id = $2, registration_number = $3, academic_standing = $4,
             program_id = $5, semester_id = $6, updated_at = $7, version = $8 WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(student.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(student.user_id.0.to_bytes()))
        .bind(&student.registration_number)
        .bind(student.academic_standing.as_ref())
        .bind(student.program_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(student.semester_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(student.updated_at)
        .bind(student.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM students WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: StudentListParams,
    ) -> DomainResult<domain::PaginatedResult<Student>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let mut query = String::from(
            "SELECT id, user_id, registration_number, academic_standing, program_id, semester_id, created_at, updated_at, version
             FROM students",
        );

        if let Some(program_id) = &params.program_id {
            query.push_str(&format!(
                " WHERE program_id = {}",
                uuid::Uuid::from_bytes(program_id.0.to_bytes())
            ));
        }

        query.push_str(" ORDER BY registration_number");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Student> = rows.into_iter().map(map_row_to_student).collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM students")
            .fetch_one(&self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Student>> {
        let rows = sqlx::query(
            "SELECT id, user_id, registration_number, academic_standing, program_id, semester_id, created_at, updated_at, version
             FROM students WHERE program_id = $1 ORDER BY registration_number",
        )
        .bind(uuid::Uuid::from_bytes(program_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_student).collect())
    }

    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Student>> {
        // students table has no department_id; return empty
        Ok(vec![])
    }

    async fn get_student_enrollments(
        &self,
        _student_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        Ok(vec![])
    }

    async fn get_by_course(&self, _course_id: EntityId) -> DomainResult<Vec<Student>> {
        Ok(vec![])
    }
}

fn map_row_to_student(row: sqlx::postgres::PgRow) -> Student {
    Student {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        user_id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("user_id").into_bytes())),
        registration_number: row.get::<String, _>("registration_number"),
        academic_standing: row.get::<String, _>("academic_standing").parse::<AcademicStanding>().unwrap(),
        program_id: row
            .get::<Option<uuid::Uuid>, _>("program_id")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        semester_id: row
            .get::<Option<uuid::Uuid>, _>("semester_id")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
