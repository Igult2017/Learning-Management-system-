//! Enrollment Services
//! Handles course application workflow, enrollment management, and eligibility checking

use crate::common::{
    ApplicationFilters, ApplicationListParams, ApplicationStatus, CourseEnrollment,
    CourseRequirementFilters, CourseRequirementListParams,
    CreateCourseRequirementCommand, CreateEligibilityRuleCommand,
    EligibilityRuleFilters, EligibilityRuleListParams, EnrollmentFilters, EnrollmentListParams,
    EnrollmentStatus, EntityId, PaginatedResult, Pagination, Sort,
    UpdateCourseRequirementCommand, UpdateEligibilityRuleCommand,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::{
    ApplicationDocument, CourseApplication, CourseRequirement, EligibilityRule,
};

/**
 * Response types for application workflow
 */

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CourseApplicationResponse {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: Option<EntityId>,
    pub enrollment_type: String,
    pub status: String,
    pub personal_details: Option<String>,
    pub required_documents: Option<String>,
    pub applied_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<EntityId>,
    pub rejection_reason: Option<String>,
    pub payment_reference: Option<String>,
    pub payment_deadline: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ApplicationDocumentResponse {
    pub id: EntityId,
    pub application_id: EntityId,
    pub document_type: String,
    pub document_name: String,
    pub file_url: String,
    pub uploaded_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EligibilityRuleResponse {
    pub id: EntityId,
    pub course_id: EntityId,
    pub rule_type: String,
    pub rule_value: String,
    pub is_required: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CourseRequirementResponse {
    pub id: EntityId,
    pub course_id: EntityId,
    pub requirement_type: String,
    pub requirement_value: String,
    pub is_mandatory: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Enrollment Service - handles course application workflow and enrollment management
#[async_trait]
pub trait EnrollmentService: Send + Sync {
    // --- Existing enrollment management ---

    async fn enroll_student(&self, cmd: EnrollStudentCommand) -> DomainResult<CourseEnrollment>;
    async fn drop_student(
        &self,
        enrollment_id: EntityId,
        reason: String,
    ) -> DomainResult<CourseEnrollment>;
    async fn get_enrollment(&self, id: EntityId) -> DomainResult<CourseEnrollment>;
    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn update_enrollment_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment>;
    async fn get_enrollment_count(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<u32>;
    async fn check_prerequisites(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool>;

    // --- Course application workflow ---

    async fn submit_application(
        &self,
        cmd: SubmitApplicationCommand,
    ) -> DomainResult<CourseApplicationResponse>;

    async fn get_application(&self, application_id: EntityId) -> DomainResult<CourseApplicationResponse>;

    async fn list_applications(
        &self,
        params: ApplicationListParams,
    ) -> DomainResult<PaginatedResult<CourseApplicationResponse>>;

    async fn get_student_applications(
        &self,
        student_id: EntityId,
    ) -> DomainResult<Vec<CourseApplicationResponse>>;

    async fn get_course_applications(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseApplicationResponse>>;

    async fn get_applications_by_status(
        &self,
        status: &str,
    ) -> DomainResult<Vec<CourseApplicationResponse>>;

    async fn review_application(
        &self,
        cmd: ReviewApplicationCommand,
    ) -> DomainResult<CourseApplicationResponse>;

    async fn request_payment(
        &self,
        cmd: RequestPaymentCommand,
    ) -> DomainResult<CourseApplicationResponse>;

    async fn verify_payment(
        &self,
        cmd: VerifyPaymentCommand,
    ) -> DomainResult<CourseApplicationResponse>;

    async fn check_duplicate_application(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool>;

    async fn check_eligibility(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool>;

    async fn get_application_documents(
        &self,
        application_id: EntityId,
    ) -> DomainResult<Vec<ApplicationDocumentResponse>>;

    async fn upload_application_document(
        &self,
        application_id: EntityId,
        document_type: String,
        document_name: String,
        file_url: String,
    ) -> DomainResult<ApplicationDocumentResponse>;

    async fn approve_application(
        &self,
        application_id: EntityId,
        reviewed_by: EntityId,
    ) -> DomainResult<CourseApplicationResponse>;

    async fn reject_application(
        &self,
        application_id: EntityId,
        reviewed_by: EntityId,
        reason: String,
    ) -> DomainResult<CourseApplicationResponse>;

    // --- Course requirements ---

    async fn create_course_requirement(
        &self,
        cmd: CreateCourseRequirementCommand,
    ) -> DomainResult<CourseRequirementResponse>;

    async fn get_course_requirement(
        &self,
        id: EntityId,
    ) -> DomainResult<CourseRequirementResponse>;

    async fn list_course_requirements(
        &self,
        params: CourseRequirementListParams,
    ) -> DomainResult<PaginatedResult<CourseRequirementResponse>>;

    async fn update_course_requirement(
        &self,
        id: EntityId,
        cmd: UpdateCourseRequirementCommand,
    ) -> DomainResult<CourseRequirementResponse>;

    async fn delete_course_requirement(&self, id: EntityId) -> DomainResult<()>;

    async fn get_course_requirements_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirementResponse>>;

    // --- Eligibility rules ---

    async fn create_eligibility_rule(
        &self,
        cmd: CreateEligibilityRuleCommand,
    ) -> DomainResult<EligibilityRuleResponse>;

    async fn get_eligibility_rule(&self, id: EntityId) -> DomainResult<EligibilityRuleResponse>;

    async fn list_eligibility_rules(
        &self,
        params: EligibilityRuleListParams,
    ) -> DomainResult<PaginatedResult<EligibilityRuleResponse>>;

    async fn update_eligibility_rule(
        &self,
        id: EntityId,
        cmd: UpdateEligibilityRuleCommand,
    ) -> DomainResult<EligibilityRuleResponse>;

    async fn delete_eligibility_rule(&self, id: EntityId) -> DomainResult<()>;

    async fn get_eligibility_rules_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRuleResponse>>;

    async fn evaluate_eligibility(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnrollStudentCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DropCourseCommand {
    pub reason: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmitApplicationCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: Option<EntityId>,
    pub personal_details: Option<String>,
    pub required_documents: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReviewApplicationCommand {
    pub application_id: EntityId,
    pub status: ApplicationStatus,
    pub rejection_reason: Option<String>,
    pub reviewed_by: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RequestPaymentCommand {
    pub application_id: EntityId,
    pub amount: i64,
    pub currency: String,
    pub payment_deadline: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VerifyPaymentCommand {
    pub application_id: EntityId,
    pub payment_reference: String,
    pub payment_status: String,
    pub verified_by: EntityId,
}
