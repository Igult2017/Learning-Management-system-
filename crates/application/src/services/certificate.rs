//! Certificate Services for course completion certificates

use crate::common::{
    CertificateListParams, EntityId, PaginatedResult, Pagination,
};
use crate::ports::CertificateRepository;
use async_trait::async_trait;
use domain::{
    errors::{DomainError, DomainResult},
    Certificate, CertificateStatus,
};
use std::sync::Arc;

/// Certificate Service
#[async_trait]
pub trait CertificateService: Send + Sync {
    async fn create_certificate(
        &self,
        cmd: CreateCertificateCommand,
    ) -> DomainResult<Certificate>;
    async fn get_certificate(&self, id: EntityId) -> DomainResult<Certificate>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Certificate>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Certificate>>;
    async fn get_by_number(&self, certificate_number: &str) -> DomainResult<Certificate>;
    async fn revoke_certificate(&self, id: EntityId) -> DomainResult<Certificate>;
    async fn reinstate_certificate(&self, id: EntityId) -> DomainResult<Certificate>;
    async fn check_expiry(&self) -> DomainResult<Vec<Certificate>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateCertificateCommand {
    pub student_id: EntityId,
    pub course_id: Option<EntityId>,
    pub title: String,
    pub description: Option<String>,
}

/// Default implementation (stub - to be wired to repositories)
pub struct CertificateServiceImpl {
    repo: Arc<dyn CertificateRepository>,
}

impl CertificateServiceImpl {
    pub fn new(repo: Arc<dyn CertificateRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl CertificateService for CertificateServiceImpl {
    async fn create_certificate(
        &self,
        cmd: CreateCertificateCommand,
    ) -> DomainResult<Certificate> {
        let cert = Certificate::new(
            cmd.student_id,
            cmd.course_id,
            cmd.title,
            cmd.description,
        );
        self.repo.create(&cert).await?;
        Ok(cert)
    }

    async fn get_certificate(&self, id: EntityId) -> DomainResult<Certificate> {
        self.repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound(format!("Certificate {id} not found")))
    }

    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Certificate>> {
        self.repo.get_by_student(student_id).await
    }

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Certificate>> {
        self.repo.get_by_course(course_id).await
    }

    async fn get_by_number(&self, certificate_number: &str) -> DomainResult<Certificate> {
        self.repo
            .get_by_number(certificate_number)
            .await?
            .ok_or(DomainError::NotFound(format!(
                "Certificate {certificate_number} not found"
            )))
    }

    async fn revoke_certificate(&self, id: EntityId) -> DomainResult<Certificate> {
        let mut cert = self.get_certificate(id).await?;
        cert.revoke();
        self.repo.update(&cert).await?;
        Ok(cert)
    }

    async fn reinstate_certificate(&self, id: EntityId) -> DomainResult<Certificate> {
        let mut cert = self.get_certificate(id).await?;
        cert.reinstate();
        self.repo.update(&cert).await?;
        Ok(cert)
    }

    async fn check_expiry(&self) -> DomainResult<Vec<Certificate>> {
        let all = self.repo.list().await?;
        let mut expired: Vec<Certificate> = all
            .into_iter()
            .filter(|c| c.is_expired() && c.status == CertificateStatus::Issued)
            .collect();
        for mut cert in &mut expired {
            cert.revoke();
            self.repo.update(cert).await?;
        }
        Ok(expired)
    }
}
