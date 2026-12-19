use crate::repositories::LecturerRepository;
use async_trait::async_trait;
use domain::{
    entities::{Lecturer, OfficeHours},
    enums::{AcademicTitle, EmploymentStatus, WeekDay},
    errors::{DomainError, DomainResult},
    value_objects::{Email, EmployeeNumber, EntityId, PhoneNumber},
};
use sqlx::PgPool;
use std::sync::Arc;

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
                hire_date, office_hours, created_at, updated_at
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
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers WHERE id = $1
            "#,
            id.0 as uuid::Uuid
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(r.id),
            user_id: EntityId::from(r.user_id),
            employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
            academic_title: r.academic_title,
            department_id: EntityId::from(r.department_id),
            employment_status: r.employment_status,
            hire_date: r.hire_date,
            office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
            created_at: r.created_at,
            updated_at: r.updated_at,
        }))
    }

    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers WHERE user_id = $1
            "#,
            user_id.0 as uuid::Uuid
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(r.id),
            user_id: EntityId::from(r.user_id),
            employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
            academic_title: r.academic_title,
            department_id: EntityId::from(r.department_id),
            employment_status: r.employment_status,
            hire_date: r.hire_date,
            office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
            created_at: r.created_at,
            updated_at: r.updated_at,
        }))
    }

    async fn get_by_employee_number(
        &self,
        employee_number: &EmployeeNumber,
    ) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers WHERE employee_number = $1
            "#,
            employee_number.as_str()
        )
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(r.id),
            user_id: EntityId::from(r.user_id),
            employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
            academic_title: r.academic_title,
            department_id: EntityId::from(r.department_id),
            employment_status: r.employment_status,
            hire_date: r.hire_date,
            office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
            created_at: r.created_at,
            updated_at: r.updated_at,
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
        params: crate::common::LecturerListParams,
    ) -> DomainResult<crate::common::PaginatedResult<Lecturer>> {
        let offset = params.pagination.offset() as i64;
        let limit = params.pagination.limit() as i64;

        let mut query = String::from(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers
            "#,
        );

        let mut conditions = Vec::new();
        let mut param_count = 0;

        if let Some(search) = &params.filters.search {
            param_count += 1;
            conditions.push(format!("(user_id IN (SELECT id FROM users WHERE first_name ILIKE ${} OR last_name ILIKE ${} OR email ILIKE ${}))", param_count, param_count, param_count));
        }
        if let Some(department_id) = &params.filters.department_id {
            param_count += 1;
            conditions.push(format!("department_id = ${}", param_count));
        }
        if let Some(employment_status) = &params.filters.employment_status {
            param_count += 1;
            conditions.push(format!("employment_status = ${}", param_count));
        }

        if !conditions.is_empty() {
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query.push_str(" ORDER BY created_at DESC");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&*self.pool).await?;

        let items: Vec<Lecturer> = rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(r.id),
                user_id: EntityId::from(r.user_id),
                employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: EntityId::from(r.department_id),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect();

        let total = sqlx::query_scalar::<_, i64>(&format!(
            "SELECT COUNT(*) FROM lecturers {}",
            if conditions.is_empty() {
                ""
            } else {
                &format!("WHERE {}", conditions.join(" AND "))
            }
        ))
        .fetch_one(&*self.pool)
        .await?;

        Ok(crate::common::PaginatedResult::new(
            items,
            total as u64,
            params.pagination,
        ))
    }

    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Lecturer>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers WHERE department_id = $1
            "#,
            department_id.0 as uuid::Uuid
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(r.id),
                user_id: EntityId::from(r.user_id),
                employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: EntityId::from(r.department_id),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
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
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers WHERE employment_status = $1
            "#,
            status as EmploymentStatus
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(r.id),
                user_id: EntityId::from(r.user_id),
                employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: EntityId::from(r.department_id),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect())
    }

    async fn get_by_academic_title(&self, title: AcademicTitle) -> DomainResult<Vec<Lecturer>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, employee_number, academic_title, department_id, employment_status,
                   hire_date, office_hours, created_at, updated_at
            FROM lecturers WHERE academic_title = $1
            "#,
            title as AcademicTitle
        )
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(r.id),
                user_id: EntityId::from(r.user_id),
                employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: EntityId::from(r.department_id),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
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
                   hire_date, office_hours, created_at, updated_at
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
                id: EntityId::from(r.id),
                user_id: EntityId::from(r.user_id),
                employee_number: EmployeeNumber::new(&r.employee_number).unwrap(),
                academic_title: r.academic_title,
                department_id: EntityId::from(r.department_id),
                employment_status: r.employment_status,
                hire_date: r.hire_date,
                office_hours: serde_json::from_value(r.office_hours).unwrap_or_default(),
                created_at: r.created_at,
                updated_at: r.updated_at,
            })
            .collect())
    }
}
