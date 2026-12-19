//! Student Repository Implementation

use crate::database::Pagination;
use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::PgPool;

/// Student Repository Implementation
pub struct StudentRepositoryImpl {
    pool: PgPool,
}

impl StudentRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl super::StudentRepository for StudentRepositoryImpl {
    async fn create(&self, student: &Student) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO students (id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
            "#,
            student.id.0 as uuid::Uuid,
            student.user_id.0 as uuid::Uuid,
            student.registration_number.as_str(),
            student.date_of_birth,
            student.gender as Gender,
            student.nationality,
            student.address,
            student.emergency_contact.as_ref().map(|ec| ec.name.clone()),
            student.emergency_contact.as_ref().map(|ec| ec.relationship.clone()),
            student.emergency_contact.as_ref().map(|ec| ec.phone.as_str()),
            student.emergency_contact.as_ref().and_then(|ec| ec.email.as_ref()).map(|e| e.as_str()),
            student.admission_date,
            student.current_status as StudentStatus,
            student.program_id.map(|id| id.0 as uuid::Uuid),
            student.department_id.map(|id| id.0 as uuid::Uuid),
            student.academic_advisor_id.map(|id| id.0 as uuid::Uuid),
            student.created_at,
            student.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Student>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at
            FROM students WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_student))
    }

    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Student>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at
            FROM students WHERE user_id = $1
            "#,
            user_id.0 as uuid::Uuid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_student))
    }

    async fn get_by_registration(
        &self,
        reg_number: &RegistrationNumber,
    ) -> DomainResult<Option<Student>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at
            FROM students WHERE registration_number = $1
            "#,
            reg_number.as_str()
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_student))
    }

    async fn update(&self, student: &Student) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE students SET date_of_birth = $2, gender = $3, nationality = $4, address = $5, emergency_contact_name = $6, emergency_contact_relationship = $7, emergency_contact_phone = $8, emergency_contact_email = $9, admission_date = $10, current_status = $11, program_id = $12, department_id = $13, academic_advisor_id = $14, updated_at = $15
            WHERE id = $1
            "#,
            student.id.0 as uuid::Uuid,
            student.date_of_birth,
            student.gender as Gender,
            student.nationality,
            student.address,
            student.emergency_contact.as_ref().map(|ec| ec.name.clone()),
            student.emergency_contact.as_ref().map(|ec| ec.relationship.clone()),
            student.emergency_contact.as_ref().map(|ec| ec.phone.as_str()),
            student.emergency_contact.as_ref().and_then(|ec| ec.email.as_ref()).map(|e| e.as_str()),
            student.admission_date,
            student.current_status as StudentStatus,
            student.program_id.map(|id| id.0 as uuid::Uuid),
            student.department_id.map(|id| id.0 as uuid::Uuid),
            student.academic_advisor_id.map(|id| id.0 as uuid::Uuid),
            student.updated_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!("DELETE FROM students WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: super::StudentListParams,
    ) -> DomainResult<domain::PaginatedResult<Student>> {
        let offset = params.pagination.offset() as i64;
        let limit = params.pagination.limit() as i64;

        let mut query = String::from(
            r#"
            SELECT id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at
            FROM students
            "#,
        );

        let mut conditions = Vec::new();
        let mut param_count = 0;

        if let Some(search) = &params.filters.search {
            param_count += 1;
            conditions.push(format!("(registration_number ILIKE ${} OR (SELECT first_name || ' ' || last_name FROM users WHERE id = students.user_id) ILIKE ${})", param_count, param_count));
        }
        if let Some(program_id) = &params.filters.program_id {
            param_count += 1;
            conditions.push(format!("program_id = ${}", param_count));
        }
        if let Some(department_id) = &params.filters.department_id {
            param_count += 1;
            conditions.push(format!("department_id = ${}", param_count));
        }
        if let Some(status) = &params.filters.status {
            param_count += 1;
            conditions.push(format!("current_status = ${}", param_count));
        }
        if let Some(academic_year_id) = &params.filters.academic_year_id {
            param_count += 1;
            conditions.push(format!(
                "program_id IN (SELECT id FROM programs WHERE academic_year_id = ${})",
                param_count
            ));
        }
        if let Some(semester_type) = &params.filters.semester_type {
            param_count += 1;
            conditions.push(format!("program_id IN (SELECT p.id FROM programs p JOIN semesters s ON p.id = s.program_id WHERE s.semester_type = ${})", param_count));
        }

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY registration_number");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&self.pool).await?;

        let items: Vec<Student> = rows.into_iter().map(map_row_to_student).collect();

        let total = sqlx::query_scalar::<_, i64>(&format!(
            "SELECT COUNT(*) FROM students {}",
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

    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Student>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at
            FROM students WHERE program_id = $1 ORDER BY registration_number
            "#,
            program_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_student).collect())
    }

    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Student>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, registration_number, date_of_birth, gender, nationality, address, emergency_contact_name, emergency_contact_relationship, emergency_contact_phone, emergency_contact_email, admission_date, current_status, program_id, department_id, academic_advisor_id, created_at, updated_at
            FROM students WHERE department_id = $1 ORDER BY registration_number
            "#,
            department_id.0 as uuid::Uuid
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_student).collect())
    }
}

fn map_row_to_student(row: sqlx::postgres::PgRow) -> Student {
    Student {
        id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("id").into_bytes(),
        )),
        user_id: EntityId::from(uuid::Uuid::from_bytes(
            row.get::<uuid::Uuid, _>("user_id").into_bytes(),
        )),
        registration_number: RegistrationNumber::new(row.get("registration_number")).unwrap(),
        date_of_birth: row.get("date_of_birth"),
        gender: row.get("gender"),
        nationality: row.get("nationality"),
        address: row.get("address"),
        emergency_contact: row
            .get::<Option<String>, _>("emergency_contact_name")
            .map(|name| EmergencyContact {
                name,
                relationship: row
                    .get::<Option<String>, _>("emergency_contact_relationship")
                    .unwrap_or_default(),
                phone: PhoneNumber::new(
                    row.get::<Option<String>, _>("emergency_contact_phone")
                        .unwrap_or_default(),
                )
                .unwrap(),
                email: row
                    .get::<Option<String>, _>("emergency_contact_email")
                    .and_then(|e| Email::new(e).ok()),
            }),
        admission_date: row.get("admission_date"),
        current_status: row.get("current_status"),
        program_id: row
            .get::<Option<uuid::Uuid>, _>("program_id")
            .map(|id| EntityId::from(uuid::Uuid::from_bytes(id.into_bytes()))),
        department_id: row
            .get::<Option<uuid::Uuid>, _>("department_id")
            .map(|id| EntityId::from(uuid::Uuid::from_bytes(id.into_bytes()))),
        academic_advisor_id: row
            .get::<Option<uuid::Uuid>, _>("academic_advisor_id")
            .map(|id| EntityId::from(uuid::Uuid::from_bytes(id.into_bytes()))),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}
