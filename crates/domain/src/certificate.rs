//! Certificate entities for course completion certificates

use crate::traits::{Entity, VersionedEntity};
use crate::value_objects::EntityId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Certificate status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CertificateStatus {
    Issued,
    Revoked,
    Expired,
}

/// Certificate entity - represents a certificate issued to a student
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Certificate {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: Option<EntityId>,
    pub certificate_number: String,
    pub title: String,
    pub description: Option<String>,
    pub status: CertificateStatus,
    pub issued_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub verification_hash: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Certificate {
    pub fn new(
        student_id: EntityId,
        course_id: Option<EntityId>,
        title: String,
        description: Option<String>,
    ) -> Self {
        let now = Utc::now();
        let certificate_number = format!("CERT-{}-{}", now.timestamp(), student_id);
        let verification_hash = format!("cert-{}-{}", certificate_number, now.timestamp());

        Self {
            id: EntityId::new(),
            student_id,
            course_id,
            certificate_number,
            title,
            description,
            status: CertificateStatus::Issued,
            issued_at: now,
            expires_at: None,
            verification_hash,
            created_at: now,
            updated_at: now,
            version: 1,
        }
    }

    pub fn is_expired(&self) -> bool {
        match self.expires_at {
            Some(expires) => expires < Utc::now(),
            None => false,
        }
    }

    pub fn revoke(&mut self) {
        self.status = CertificateStatus::Revoked;
        self.updated_at = Utc::now();
    }

    pub fn reinstate(&mut self) {
        self.status = CertificateStatus::Issued;
        self.updated_at = Utc::now();
    }
}

impl Entity for Certificate {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Certificate {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Certificate template entity - templates for generating certificates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificateTemplate {
    pub id: EntityId,
    pub name: String,
    pub description: Option<String>,
    pub template_html: String,
    pub is_default: bool,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl CertificateTemplate {
    pub fn new(name: String, description: Option<String>, template_html: String, created_by: EntityId) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new(),
            name,
            description,
            template_html,
            is_default: false,
            created_by,
            created_at: now,
            updated_at: now,
            version: 1,
        }
    }
}

impl Entity for CertificateTemplate {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CertificateTemplate {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
