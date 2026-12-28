//! Certificate Repository Implementation

use application::ports::CertificateRepository;
use async_trait::async_trait;
use domain::{
    certificate::Certificate,
    enums::CertificateStatus,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use sqlx::{PgPool, Row};
use ulid::Ulid;

#[derive(Clone)]
pub struct CertificateRepositoryImpl {
    pool: PgPool,
}

impl CertificateRepositoryImpl {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CertificateRepository for CertificateRepositoryImpl {
    async fn create(&self, certificate: &Certificate) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO certificates (id, student_id, course_id, certificate_number, title, description, status, issued_at, expires_at, verification_hash, created_at, updated_at, version)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        )
        .bind(uuid::Uuid::from_bytes(certificate.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(certificate.student_id.0.to_bytes()))
        .bind(certificate.course_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(&certificate.certificate_number)
        .bind(&certificate.title)
        .bind(&certificate.description)
        .bind(certificate.status.as_ref())
        .bind(certificate.issued_at)
        .bind(certificate.expires_at)
        .bind(&certificate.verification_hash)
        .bind(certificate.created_at)
        .bind(certificate.updated_at)
        .bind(certificate.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Certificate>> {
        let row = sqlx::query(
            "SELECT id, student_id, course_id, certificate_number, title, description, status, issued_at, expires_at, verification_hash, created_at, updated_at, version
             FROM certificates WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_certificate))
    }

    async fn update(&self, certificate: &Certificate) -> DomainResult<()> {
        sqlx::query(
            "UPDATE certificates SET student_id = $2, course_id = $3, certificate_number = $4,
             title = $5, description = $6, status = $7, issued_at = $8, expires_at = $9,
             verification_hash = $10, updated_at = $11, version = $12 WHERE id = $1",
        )
        .bind(uuid::Uuid::from_bytes(certificate.id.0.to_bytes()))
        .bind(uuid::Uuid::from_bytes(certificate.student_id.0.to_bytes()))
        .bind(certificate.course_id.map(|id| uuid::Uuid::from_bytes(id.0.to_bytes())))
        .bind(&certificate.certificate_number)
        .bind(&certificate.title)
        .bind(&certificate.description)
        .bind(certificate.status.as_ref())
        .bind(certificate.issued_at)
        .bind(certificate.expires_at)
        .bind(&certificate.verification_hash)
        .bind(certificate.updated_at)
        .bind(certificate.version)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn delete(&self, id: EntityId) -> DomainResult<()> {
        sqlx::query("DELETE FROM certificates WHERE id = $1")
            .bind(uuid::Uuid::from_bytes(id.0.to_bytes()))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list(&self) -> DomainResult<Vec<Certificate>> {
        let rows = sqlx::query(
            "SELECT id, student_id, course_id, certificate_number, title, description, status, issued_at, expires_at, verification_hash, created_at, updated_at, version
             FROM certificates ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_certificate).collect())
    }

    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Certificate>> {
        let rows = sqlx::query(
            "SELECT id, student_id, course_id, certificate_number, title, description, status, issued_at, expires_at, verification_hash, created_at, updated_at, version
             FROM certificates WHERE student_id = $1 ORDER BY created_at DESC",
        )
        .bind(uuid::Uuid::from_bytes(student_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_certificate).collect())
    }

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Certificate>> {
        let rows = sqlx::query(
            "SELECT id, student_id, course_id, certificate_number, title, description, status, issued_at, expires_at, verification_hash, created_at, updated_at, version
             FROM certificates WHERE course_id = $1 ORDER BY created_at DESC",
        )
        .bind(uuid::Uuid::from_bytes(course_id.0.to_bytes()))
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(map_row_to_certificate).collect())
    }

    async fn get_by_number(&self, certificate_number: &str) -> DomainResult<Option<Certificate>> {
        let row = sqlx::query(
            "SELECT id, student_id, course_id, certificate_number, title, description, status, issued_at, expires_at, verification_hash, created_at, updated_at, version
             FROM certificates WHERE certificate_number = $1",
        )
        .bind(certificate_number)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_row_to_certificate))
    }
}

fn map_row_to_certificate(row: sqlx::postgres::PgRow) -> Certificate {
    Certificate {
        id: EntityId::from(Ulid::from_bytes(row.get::<uuid::Uuid, _>("id").into_bytes())),
        student_id: EntityId::from(Ulid::from_bytes(
            row.get::<uuid::Uuid, _>("student_id").into_bytes(),
        )),
        course_id: row
            .get::<Option<uuid::Uuid>, _>("course_id")
            .map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
        certificate_number: row.get("certificate_number"),
        title: row.get("title"),
        description: row.get("description"),
        status: row.get::<String, _>("status").parse::<CertificateStatus>().unwrap(),
        issued_at: row.get("issued_at"),
        expires_at: row.get("expires_at"),
        verification_hash: row.get("verification_hash"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        version: row.get("version"),
    }
}
