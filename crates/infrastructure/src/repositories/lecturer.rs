use application::ports::LecturerRepository;
use async_trait::async_trait;
use domain::{
    entities::{Lecturer, OfficeHours},
    enums::{AcademicTitle, EmploymentStatus, WeekDay},
    errors::{DomainError, DomainResult},
    value_objects::{Email, EmployeeNumber, EntityId, PhoneNumber},
};
use sqlx::{PgPool, Row};
use std::sync::Arc;
use ulid::Ulid;

#[derive(Clone)]
pub struct LecturerRepositoryImpl {
    pool: Arc<PgPool>,
}

impl LecturerRepositoryImpl {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LecturerRepository for LecturerRepositoryImpl {
    async fn create(&self, lecturer: &Lecturer) -> DomainResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO lecturers (
                id, user_id, employee_number, academic_title, department_id, employment_status,
                hire_date, office_hours, created_at, updated_at, version
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
            lecturer.id.0 as uuid::Uuid,
            lecturer.user_id.0 as uuid::Uuid,
            lecturer.employee_number.as_str(),
            lecturer.academic_title as AcademicTitle,
            lecturer.department_id.0 as uuid::Uuid,
            lecturer.employment_status as EmploymentStatus,
            lecturer.hire_date,
            serde_json::to_value(&lecturer.office_hours)?,
            lecturer.created_at,
            lecturer.updated_at
        )
        .execute(&*self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
            user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
            employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
            academic_title: r.academic_title,
            department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            employment_status: r.employment_status,
            hire_date: r.hire_date,
            office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
            created_at: r.created_at,
            updated_at: r.updated_at,
            version: r.version,
        }))
    }

    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE user_id = $1
            "#,
            user_id.0 as uuid::Uuid
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
            user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
            employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
            academic_title: r.academic_title,
            department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            employment_status: r.employment_status,
            hire_date: r.hire_date,
            office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
            created_at: r.created_at,
            updated_at: r.updated_at,
            version: r.version,
        }))
    }

    async fn get_by_employee_number(
        &self,
        employee_number: &EmployeeNumber,
    ) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE employee_number = $1
            "#,
            employee_number.as_str()
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
            user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
            employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
            academic_title: r.academic_title,
            department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            employment_status: r.employment_status,
            hire_date: r.hire_date,
            office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
            created_at: r.created_at,
            updated_at: r.updated_at,
            version: r.version,
        }))
    }

    async fn update(&self, lecturer: &Lecturer) -> DomainResult<()> {
        sqlx::query!(
            r#"
            UPDATE lecturers SET
                user_id = $2, employee_number = $3, academic_title = $4, department_id = $5,
                employment_status = $6, hire_date = $7, office_hours = $8, updated_at = $9
            WHERE id = $1
            "#,
            lecturer.id.0 as uuid::Uuid,
            lecturer.user_id.0 as uuid::Uuid,
            lecturer.employee_number.as_str(),
            lecturer.academic_title as AcademicTitle,
            lecturer.department_id.0 as uuid::Uuid,
            lecturer.employment_status as EmploymentStatus,
            lecturer.hire_date,
            serde_json::to_value(&lecturer.office_hours)?,
            lecturer.updated_at
        )
        .execute(&*self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query!("DELETE FROM lecturers WHERE id = $1", id.0 as uuid::Uuid)
            .execute(&*self.pool)
            .await?;
        Ok(())
    }

    async fn list(
        &self,
        params: application::common::LecturerListParams,
    ) -> DomainResult<domain::PaginatedResult<Lecturer>> {
        let offset = ((params.page.saturating_sub(1)) as i64) * (params.per_page as i64);
        let limit = params.per_page as i64;

        let query = String::from(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version, version
            FROM lecturers
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        );

        let rows = sqlx::query(&query)
            .bind(limit as i64)
            .bind(offset as i64)
            .fetch_all(&*self.pool)
            .await?;

        let items: Vec<Lecturer> = rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(
                    r.get::<uuid::Uuid, _>("id").into_bytes(),
                )),
                user_id: EntityId::from(Ulid::from_bytes(
                    r.get::<uuid::Uuid, _>("user_id").into_bytes(),
                )),
                employee_number: EmployeeNumber::new(
                    r.get::<String, _>("employee_number"),
                )
                .unwrap(),
                academic_title: r.get::<Option<String>, _>("academic_title"),
                department_id: r
                    .get::<Option<uuid::Uuid>, _>("department_id")
                    .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                employment_status: r.get::<String, _>("employment_status"),
                hire_date: r.get("hire_date"),
                office_hours: serde_json::from_value(
                    r.get::<serde_json::Value, _>("office_hours"),
                )
                .unwrap_or_default(),
                created_at: r.get("created_at"),
                updated_at: r.get("updated_at"),
                version: r.get::<i64, _>("version"),
            })
            .collect();

        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM lecturers")
            .fetch_one(&*self.pool)
            .await?;

        Ok(domain::PaginatedResult::new(
            items,
            total as u64,
            params.page,
            params.per_page,
        ))
    }

    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Lecturer>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE department_id = $1
            "#,
            department_id.0 as uuid::Uuid
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
                user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
                employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            version: r.version,
            })
            .collect())
    }

    async fn get_by_employment_status(
        &self,
        status: EmploymentStatus,
    ) -> DomainResult<Vec<Lecturer>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE employment_status = $1
            "#,
            status as EmploymentStatus
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
                user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
                employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            version: r.version,
            })
            .collect())
    }

    async fn get_by_academic_title(&self, title: AcademicTitle) -> DomainResult<Vec<Lecturer>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE academic_title = $1
            "#,
            title as AcademicTitle
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
                user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
                employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            version: r.version,
            })
            .collect())
    }

    async fn get_by_hire_date_range(
        &self,
        start: chrono::NaiveDate,
        end: chrono::NaiveDate,
    ) -> DomainResult<Vec<Lecturer>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at, version
            FROM lecturers WHERE hire_date BETWEEN $1 AND $2
            "#,
            start,
            end
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(r.id.into_bytes())),
                user_id: EntityId::from(Ulid::from_bytes(r.user_id.into_bytes())),
                employee_number: EmployeeNumber::new(r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: r.department_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            version: r.version,
            })
            .collect())
    }
}
