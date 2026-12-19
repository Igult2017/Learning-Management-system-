//! Certificate Tests

use async_trait::async_trait;
use domain::{
    entities::*,
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
    EntityId,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Mock Certificate Repository
struct MockCertificateRepo {
    certificates: Mutex<HashMap<EntityId, Certificate>>,
    templates: Mutex<HashMap<EntityId, CertificateTemplate>>,
}

impl MockCertificateRepo {
    fn new() -> Self {
        Self {
            certificates: Mutex::new(HashMap::new()),
            templates: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl application::ports::CertificateRepository for MockCertificateRepo {
    async fn create(&self, cert: &Certificate) -> DomainResult<()> {
        self.certificates
            .lock()
            .unwrap()
            .insert(cert.id, cert.clone());
        Ok(())
    }

    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Certificate>> {
        Ok(self.certificates.lock().unwrap().get(&id).cloned())
    }

    async fn update(&self, cert: &Certificate) -> DomainResult<()> {
        self.certificates
            .lock()
            .unwrap()
            .insert(cert.id, cert.clone());
        Ok(())
    }

    async fn delete(&self, _: EntityId) -> DomainResult<()> {
        Ok(())
    }

    async fn list(
        &self,
        _: application::common::CertificateListParams,
    ) -> DomainResult<application::common::PaginatedResult<Certificate>> {
        Ok(Default::default())
    }

    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Certificate>> {
        Ok(self
            .certificates
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.student_id == student_id)
            .cloned()
            .collect())
    }

    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Certificate>> {
        Ok(self
            .certificates
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.course_id == Some(course_id))
            .cloned()
            .collect())
    }

    async fn get_by_number(&self, number: &str) -> DomainResult<Option<Certificate>> {
        Ok(self
            .certificates
            .lock()
            .unwrap()
            .values()
            .find(|c| c.certificate_number == number)
            .cloned())
    }

    async fn get_template(&self, id: EntityId) -> DomainResult<Option<CertificateTemplate>> {
        Ok(self.templates.lock().unwrap().get(&id).cloned())
    }
}

#[tokio::test]
async fn test_certificate_creation() {
    let repo = Arc::new(MockCertificateRepo::new());

    let student_id = EntityId::new();
    let course_id = EntityId::new();

    let cert = Certificate::new(
        student_id,
        Some(course_id),
        None,
        EntityId::new(),
        "Certificate of Completion".to_string(),
        "Successfully completed Introduction to Computer Science".to_string(),
    );

    assert_eq!(cert.student_id, student_id);
    assert_eq!(cert.course_id, Some(course_id));
    assert_eq!(cert.title, "Certificate of Completion");
    assert_eq!(cert.status, CertificateStatus::Issued);
    assert!(!cert.certificate_number.is_empty());
    assert!(!cert.verification_hash.is_empty());
}

#[tokio::test]
async fn test_certificate_verification() {
    let repo = Arc::new(MockCertificateRepo::new());

    let student_id = EntityId::new();
    let cert = Certificate::new(
        student_id,
        None,
        None,
        EntityId::new(),
        "Test Certificate".to_string(),
        "Test".to_string(),
    );

    let cert_number = cert.certificate_number.clone();
    let verification_hash = cert.verification_hash.clone();

    repo.create(&cert).await.unwrap();

    // Test verification by number
    let found = repo.get_by_number(&cert_number).await.unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().verification_hash, verification_hash);

    // Test verification by student
    let student_certs = repo.get_by_student(student_id).await.unwrap();
    assert_eq!(student_certs.len(), 1);
}

#[tokio::test]
async fn test_certificate_revocation() {
    let repo = Arc::new(MockCertificateRepo::new());

    let cert = Certificate::new(
        EntityId::new(),
        None,
        None,
        EntityId::new(),
        "Test".to_string(),
        "Test".to_string(),
    );

    let cert_id = cert.id;
    repo.create(&cert).await.unwrap();

    // Revoke certificate
    let mut revoked = repo.get_by_id(cert_id).await.unwrap().unwrap();
    revoked.status = CertificateStatus::Revoked;
    repo.update(&revoked).await.unwrap();

    let updated = repo.get_by_id(cert_id).await.unwrap().unwrap();
    assert_eq!(updated.status, CertificateStatus::Revoked);
}

#[tokio::test]
async fn test_certificate_template() {
    let repo = Arc::new(MockCertificateRepo::new());

    let template = CertificateTemplate::new(
        "Completion Certificate".to_string(),
        "Standard completion template".to_string(),
        "<html><body>{{student_name}} completed {{course_name}}</body></html>".to_string(),
    );

    assert_eq!(template.name, "Completion Certificate");
    assert!(template.template_html.contains("{{student_name}}"));
    assert!(template.template_html.contains("{{course_name}}"));
    assert!(template.is_active);
}

#[tokio::test]
async fn test_certificate_expiration() {
    let repo = Arc::new(MockCertificateRepo::new());

    let mut cert = Certificate::new(
        EntityId::new(),
        None,
        None,
        EntityId::new(),
        "Expiring Certificate".to_string(),
        "Test".to_string(),
    );

    cert.expires_at = Some(chrono::Utc::now() - chrono::Duration::days(1));

    assert!(cert.is_expired());

    let mut valid_cert = Certificate::new(
        EntityId::new(),
        None,
        None,
        EntityId::new(),
        "Valid Certificate".to_string(),
        "Test".to_string(),
    );

    valid_cert.expires_at = Some(chrono::Utc::now() + chrono::Duration::days(365));

    assert!(!valid_cert.is_expired());
}
