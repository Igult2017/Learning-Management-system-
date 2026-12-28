//! Lecturer Repository Implementation

use application::ports::LecturerRepository;
use async_trait::async_trait;
use domain::{
    entities::Lecturer,
    errors::{DomainError, DomainResult},
    value_objects::{EmployeeNumber, EntityId},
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
        sqlx::query(
            "INSERT INTO lecturers (id, user_id, employee_number, department_id, academic_title, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(uuid::Uuid::from_bytes(lecturer.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(lecturer.user_id.0.to_bytes()))
        .bind(&lecturer.employee_number)
        .bind(lecturer
            .department_id
            .map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(&lecturer.academic_title)
        .bind(lecturer.created_at)
        .bind(lecturer.updated_at)
        .bind(lecturer.version)
        .execute(&*self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query(
            "SELECT id, user_id, employee_number, department_id, academic_title, created_at, updated_at, version
             FROM lecturers WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(Ulid::from_bytes(
                r.get::<uuid::Uuid, _>("id").into_bytes(),
            )),
            user_id: EntityId::from(Ulid::from_bytes(
                r.get::<uuid::Uuid, _>("user_id").into_bytes(),
            )),
            employee_number: r.get("employee_number"),
            department_id: r
                .get::<Option<uuid::Uuid>, _>("department_id")
                .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            academic_title: r.get("academic_title"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
            version: r.get("version"),
        }))
    }

    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query(
            "SELECT id, user_id, employee_number, department_id, academic_title, created_at, updated_at, version
             FROM lecturers WHERE user_id = $1",
        )
        .bind(uuid::Uuid::from_bytes(user_id.0.to_bytes()))
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(Ulid::from_bytes(
                r.get::<uuid::Uuid, _>("id").into_bytes(),
            )),
            user_id: EntityId::from(Ulid::from_bytes(
                r.get::<uuid::Uuid, _>("user_id").into_bytes(),
            )),
            employee_number: r.get("employee_number"),
            department_id: r
                .get::<Option<uuid::Uuid>, _>("department_id")
                .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            academic_title: r.get("academic_title"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
            version: r.get("version"),
        }))
    }

    async fn get_by_employee_number(
        &self,
        emp_number: &EmployeeNumber,
    ) -> DomainResult<Option<Lecturer>> {
        let row = sqlx::query(
            "SELECT id, user_id, employee_number, department_id, academic_title, created_at, updated_at, version
             FROM lecturers WHERE employee_number = $1",
        )
        .bind(emp_number.as_str())
        .fetch_optional(&*self.pool)
        .await?;

        Ok(row.map(|r| Lecturer {
            id: EntityId::from(Ulid::from_bytes(
                r.get::<uuid::Uuid, _>("id").into_bytes(),
            )),
            user_id: EntityId::from(Ulid::from_bytes(
                r.get::<uuid::Uuid, _>("user_id").into_bytes(),
            )),
            employee_number: r.get("employee_number"),
            department_id: r
                .get::<Option<uuid::Uuid>, _>("department_id")
                .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            academic_title: r.get("academic_title"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
            version: r.get("version"),
        }))
    }

    async fn update(&self, lecturer: &Lecturer) -> DomainResult<()> {
        sqlx::query(
            "UPDATE lecturers SET user_id = $2, employee_number = $3, department_id = $4,
             academic_title = $5, updated_at = $6, version = $7 WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(lecturer.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(lecturer.user_id.0.to_bytes()))
        .bind(&lecturer.employee_number)
        .bind(lecturer
            .department_id
            .map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(&lecturer.academic_title)
        .bind(lecturer.updated_at)
        .bind(lecturer.version)
        .execute(&*self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM lecturers WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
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

        let mut query = String::from(
            "SELECT id, user_id, employee_number, department_id, academic_title, created_at, updated_at, version
             FROM lecturers",
        );

        query.push_str(" ORDER BY employee_number");
        query.push_str(&format!(" LIMIT {} OFFSET {}", limit, offset));

        let rows = sqlx::query(&query).fetch_all(&*self.pool).await?;

        let items: Vec<Lecturer> = rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(
                    r.get::<uuid::Uuid, _>("id").into_bytes(),
                )),
                user_id: EntityId::from(Ulid::from_bytes(
                    r.get::<uuid::Uuid, _>("user_id").into_bytes(),
                )),
                employee_number: r.get("employee_number"),
                department_id: r
                    .get::<Option<uuid::Uuid>, _>("department_id")
                    .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                academic_title: r.get("academic_title"),
                created_at: r.get("created_at"),
                updated_at: r.get("updated_at"),
                version: r.get("version"),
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
        let rows = sqlx::query(
            "SELECT id, user_id, employee_number, department_id, academic_title, created_at, updated_at, version
             FROM lecturers WHERE department_id = $1 ORDER BY employee_number",
        )
        .bind(uuid::Uuid::from_bytes(department_id.0.to_bytes()))
        .fetch_all(&*self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| Lecturer {
                id: EntityId::from(Ulid::from_bytes(
                    r.get::<uuid::Uuid, _>("id").into_bytes(),
                )),
                user_id: EntityId::from(Ulid::from_bytes(
                    r.get::<uuid::Uuid, _>("user_id").into_bytes(),
                )),
                employee_number: r.get("employee_number"),
                department_id: r
                    .get::<Option<uuid::Uuid>, _>("department_id")
                    .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
                academic_title: r.get("academic_title"),
                created_at: r.get("created_at"),
                updated_at: r.get("updated_at"),
                version: r.get("version"),
            })
            .collect())
    }
}
