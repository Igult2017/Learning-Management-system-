//! Enrollment Service Implementation

use crate::common::{
    ApplicationFilters, ApplicationListParams, ApplicationStatus, CourseEnrollment,
    CourseRequirementFilters, CourseRequirementListParams,
    CreateCourseRequirementCommand, CreateEligibilityRuleCommand,
    EligibilityRuleFilters, EligibilityRuleListParams, EnrollmentFilters, EnrollmentListParams,
    EnrollmentStatus, EntityId, PaginatedResult, Pagination, Sort,
    UpdateCourseRequirementCommand, UpdateEligibilityRuleCommand,
    CourseApplicationResponse, ApplicationDocumentResponse,
    EligibilityRuleResponse, CourseRequirementResponse,
};
use crate::services::enrollment::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::enums::EnrollmentType;
use std::sync::Arc;
use sqlx::PgPool;
use uuid::Uuid;

/// Enrollment Service Implementation
pub struct EnrollmentServiceImpl {
    pool: PgPool,
    email_service: Option<Arc<dyn crate::ports::EmailService>>,
    sms_service: Option<Arc<dyn crate::ports::SmsService>>,
}

impl EnrollmentServiceImpl {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            email_service: None,
            sms_service: None,
        }
    }

    pub fn with_communication(
        pool: PgPool,
        email_service: Arc<dyn crate::ports::EmailService>,
        sms_service: Arc<dyn crate::ports::SmsService>,
    ) -> Self {
        Self {
            pool,
            email_service: Some(email_service),
            sms_service: Some(sms_service),
        }
    }

    /// Get course details for enrollment (price, enrollment_type, etc.)
    async fn get_course_for_enrollment(&self, course_id: EntityId) -> DomainResult<CourseEnrollmentInfo> {
        // TODO: Query from database
        // For now return mock data
        Ok(CourseEnrollmentInfo {
            id: course_id,
            enrollment_type: Some("Paid".to_string()),
            price: Some(10000), // $100 in cents
        })
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CourseEnrollmentInfo {
    pub id: EntityId,
    pub enrollment_type: Option<String>,
    pub price: Option<i64>,
}

    /// Generate username and temporary password for a student
    fn generate_credentials(&self, first_name: &str, last_name: &str, student_id: &str) -> (String, String) {
        let base = format!("{}{}", first_name.to_lowercase(), last_name.to_lowercase());
        let username = format!("{}{}", base, &student_id[..6]);
        let password = format!("{}{}{}", 
            first_name.chars().next().unwrap_or('A').to_uppercase(),
            last_name.chars().next().unwrap_or('B').to_uppercase(),
            &student_id[..4]
        );
        (username, password)
    }

    /// Send credentials via email
    async fn send_credentials_email(&self, email: &str, username: &str, password: &str, course_name: &str) -> DomainResult<()> {
        if let Some(email_service) = &self.email_service {
            let subject = format!("Your Course Access Credentials for {}", course_name);
            let body = format!(
                "Welcome to {}!\n\nYour login credentials:\nUsername: {}\nPassword: {}\n\nPlease log in at the portal and change your password immediately.\n\nRegards,\nThe College Team",
                course_name, username, password
            );
            email_service.send_email(&[email.to_string()], &subject, &body, false).await?;
        }
        Ok(())
    }

    /// Send credentials via WhatsApp
    async fn send_credentials_whatsapp(&self, phone: &str, username: &str, password: &str, course_name: &str) -> DomainResult<()> {
        if let Some(sms_service) = &self.sms_service {
            let message = format!(
                "Welcome to {}! Your login: Username: {} Password: {}. Please change password on first login.",
                course_name, username, password
            );
            sms_service.send_whatsapp(phone, &message).await?;
        }
        Ok(())
    }

    /// Auto-enroll student in course
    async fn auto_enroll_student(&self, student_id: EntityId, course_id: EntityId, semester_id: Option<EntityId>) -> DomainResult<CourseEnrollment> {
        let enrollment = CourseEnrollment {
            id: EntityId::new(),
            student_id,
            course_id,
            semester_id: semester_id.unwrap_or_else(EntityId::new),
            status: EnrollmentStatus::Enrolled,
            enrolled_at: Utc::now(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        // TODO: Insert into database
        // sqlx::query!("INSERT INTO course_enrollments ...").execute(&self.pool).await?;

        Ok(enrollment)
    }
}

#[async_trait]
impl EnrollmentService for EnrollmentServiceImpl {
    // --- Existing enrollment management ---

    async fn enroll_student(&self, cmd: EnrollStudentCommand) -> DomainResult<CourseEnrollment> {
        self.auto_enroll_student(cmd.student_id, cmd.course_id, Some(cmd.semester_id)).await
    }

    async fn drop_student(
        &self,
        enrollment_id: EntityId,
        reason: String,
    ) -> DomainResult<CourseEnrollment> {
        // TODO: Update enrollment status to Dropped
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_enrollment(&self, id: EntityId) -> DomainResult<CourseEnrollment> {
        // TODO: Query from database
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        // TODO: Query from database
        Ok(vec![])
    }

    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        // TODO: Query from database
        Ok(vec![])
    }

    async fn update_enrollment_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment> {
        // TODO: Update in database
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_enrollment_count(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<u32> {
        // TODO: Query count from database
        Ok(0)
    }

    async fn check_prerequisites(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool> {
        // TODO: Check prerequisites
        Ok(true)
    }

    // --- Course application workflow ---

    async fn submit_application(
        &self,
        cmd: SubmitApplicationCommand,
    ) -> DomainResult<CourseApplicationResponse> {
        let now = Utc::now();
        
        // Check eligibility first
        let is_eligible = self.check_eligibility(cmd.student_id, cmd.course_id).await?;
        
        // Get course to determine enrollment type and price
        let course = self.get_course_for_enrollment(cmd.course_id).await?;
        let enrollment_type = course.enrollment_type.unwrap_or("Free".to_string());
        let course_price = course.price.unwrap_or(0);
        
        let (status, reviewed_at, payment_reference) = if is_eligible {
            if enrollment_type == "Free" {
                (ApplicationStatus::Approved.to_string(), Some(now), None)
            } else {
                (ApplicationStatus::Approved.to_string(), Some(now), None)
            }
        } else {
            (ApplicationStatus::Rejected.to_string(), Some(now), None)
        };
        
        let application = CourseApplicationResponse {
            id: EntityId::new(),
            student_id: cmd.student_id,
            course_id: cmd.course_id,
            semester_id: cmd.semester_id,
            enrollment_type: enrollment_type.clone(),
            status: status.clone(),
            personal_details: cmd.personal_details,
            required_documents: cmd.required_documents,
            applied_at: now,
            reviewed_at,
            reviewed_by: if is_eligible { Some(EntityId::new()) } else { None }, // System user
            rejection_reason: if !is_eligible { Some("Does not meet course requirements".to_string()) } else { None },
            payment_reference: None,
            payment_deadline: if enrollment_type == "Paid" && is_eligible { 
                Some(now + chrono::Duration::days(7)) 
            } else { None },
            created_at: now,
        };
        
        // TODO: Insert into database
        
        // If eligible and Paid, auto-request payment
        if is_eligible && enrollment_type == "Paid" {
            let _ = self.request_payment(RequestPaymentCommand {
                application_id: application.id,
                amount: course_price,
                currency: "USD".to_string(),
                payment_deadline: Some((now + chrono::Duration::days(7)).to_rfc3339()),
            }).await;
        }
        
        // If eligible and Free, auto-enroll
        if is_eligible && enrollment_type == "Free" {
            if let Some(semester_id) = cmd.semester_id {
                let _ = self.auto_enroll_student(cmd.student_id, cmd.course_id, Some(semester_id)).await;
            }
        }
        
        Ok(application)
    }

    async fn get_application(&self, application_id: EntityId) -> DomainResult<CourseApplicationResponse> {
        // TODO: Query from database
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn list_applications(
        &self,
        params: ApplicationListParams,
    ) -> DomainResult<PaginatedResult<CourseApplicationResponse>> {
        // TODO: Query from database
        Ok(PaginatedResult::new(vec![], 0, params.pagination))
    }

    async fn get_student_applications(
        &self,
        student_id: EntityId,
    ) -> DomainResult<Vec<CourseApplicationResponse>> {
        // TODO: Query from database
        Ok(vec![])
    }

    async fn get_course_applications(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseApplicationResponse>> {
        // TODO: Query from database
        Ok(vec![])
    }

    async fn get_applications_by_status(
        &self,
        status: &str,
    ) -> DomainResult<Vec<CourseApplicationResponse>> {
        // TODO: Query from database
        Ok(vec![])
    }

    async fn review_application(
        &self,
        cmd: ReviewApplicationCommand,
    ) -> DomainResult<CourseApplicationResponse> {
        let application = self.get_application(cmd.application_id).await?;
        
        let new_status = match cmd.status {
            ApplicationStatus::Approved => ApplicationStatus::Approved,
            ApplicationStatus::Rejected => ApplicationStatus::Rejected,
            _ => ApplicationStatus::UnderReview,
        };

        // TODO: Update application in database
        let updated = CourseApplicationResponse {
            status: new_status.to_string(),
            reviewed_at: Some(Utc::now()),
            reviewed_by: Some(cmd.reviewed_by),
            rejection_reason: cmd.rejection_reason,
            ..application
        };

        // AUTO-ENROLLMENT LOGIC for FREE courses
        if new_status == ApplicationStatus::Approved {
            // Get course enrollment type
            // For now, assume we can get it from course
            // If Free -> auto-enroll
            // If Paid -> set to PaymentPending
            
            // This is where we'd check the course's enrollment_type
            // For now, we'll simulate with a placeholder
            let enrollment_type = "Free"; // Would come from course config
            
            if enrollment_type == "Free" {
                // Auto-enroll the student
                if let Some(semester_id) = updated.semester_id {
                    let _ = self.auto_enroll_student(updated.student_id, updated.course_id, Some(semester_id)).await;
                }
            } else if enrollment_type == "Paid" {
                // Update status to PaymentPending
                // Would update application status in DB
            }
        }

        Ok(updated)
    }

    async fn request_payment(
        &self,
        cmd: RequestPaymentCommand,
    ) -> DomainResult<CourseApplicationResponse> {
        let application = self.get_application(cmd.application_id).await?;
        
        // TODO: Update application with payment info
        let updated = CourseApplicationResponse {
            payment_reference: Some(Uuid::new_v4().to_string()),
            payment_deadline: cmd.payment_deadline.and_then(|s| DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&Utc))),
            ..application
        };

        // TODO: Update in database
        Ok(updated)
    }

    async fn verify_payment(
        &self,
        cmd: VerifyPaymentCommand,
    ) -> DomainResult<CourseApplicationResponse> {
        let application = self.get_application(cmd.application_id).await?;
        
        // Check if payment is verified
        let payment_verified = matches!(cmd.payment_status.as_str(), "verified" | "paid" | "completed");
        
        let updated = if payment_verified {
            // AUTO-ENROLLMENT LOGIC for PAID courses after payment verification
            // Auto-enroll the student
            if let Some(semester_id) = application.semester_id {
                let enrollment = self.auto_enroll_student(application.student_id, application.course_id, Some(semester_id)).await?;
                
                // Generate credentials for student
                let student = self.get_student_for_credentials(application.student_id).await?;
                let course_name = self.get_course_name(application.course_id).await?;
                let (username, password) = self.generate_credentials(&student.first_name, &student.last_name, &application.student_id.to_string());
                
                // Store credentials (password should be hashed in real implementation)
                self.store_student_credentials(application.student_id, &username, &password).await?;
                
                // Send credentials to student
                let _ = self.send_credentials_email(&student.email, &username, &password, &course_name).await;
                if let Some(phone) = student.phone {
                    let _ = self.send_credentials_whatsapp(&phone, &username, &password, &course_name).await;
                }
            }
            
            CourseApplicationResponse {
                status: ApplicationStatus::Approved.to_string(),
                reviewed_at: Some(Utc::now()),
                payment_reference: Some(cmd.payment_reference.clone()),
                ..application
            }
        } else {
            CourseApplicationResponse {
                status: ApplicationStatus::PaymentFailed.to_string(),
                ..application
            }
        };

        // TODO: Update in database
        Ok(updated)
    }

    async fn check_duplicate_application(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool> {
        // TODO: Query from database
        Ok(false)
    }

    async fn check_eligibility(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool> {
        // TODO: Check prerequisites, capacity, etc.
        Ok(true)
    }

    async fn get_application_documents(
        &self,
        application_id: EntityId,
    ) -> DomainResult<Vec<ApplicationDocumentResponse>> {
        Ok(vec![])
    }

    async fn upload_application_document(
        &self,
        application_id: EntityId,
        document_type: String,
        document_name: String,
        file_url: String,
    ) -> DomainResult<ApplicationDocumentResponse> {
        let doc = ApplicationDocumentResponse {
            id: EntityId::new(),
            application_id,
            document_type,
            document_name,
            file_url,
            uploaded_at: Utc::now(),
            created_at: Utc::now(),
        };
        // TODO: Insert into database
        Ok(doc)
    }

    async fn approve_application(
        &self,
        application_id: EntityId,
        reviewed_by: EntityId,
    ) -> DomainResult<CourseApplicationResponse> {
        self.review_application(ReviewApplicationCommand {
            application_id,
            status: ApplicationStatus::Approved,
            rejection_reason: None,
            reviewed_by,
        }).await
    }

    async fn reject_application(
        &self,
        application_id: EntityId,
        reviewed_by: EntityId,
        reason: String,
    ) -> DomainResult<CourseApplicationResponse> {
        self.review_application(ReviewApplicationCommand {
            application_id,
            status: ApplicationStatus::Rejected,
            rejection_reason: Some(reason),
            reviewed_by,
        }).await
    }

    // --- Course requirements ---
    async fn create_course_requirement(
        &self,
        _cmd: CreateCourseRequirementCommand,
    ) -> DomainResult<CourseRequirementResponse> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_course_requirement(&self, _id: EntityId) -> DomainResult<CourseRequirementResponse> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn list_course_requirements(
        &self,
        _params: CourseRequirementListParams,
    ) -> DomainResult<PaginatedResult<CourseRequirementResponse>> {
        Ok(PaginatedResult::new(vec![], 0, Pagination::default()))
    }

    async fn update_course_requirement(
        &self,
        _id: EntityId,
        _cmd: UpdateCourseRequirementCommand,
    ) -> DomainResult<CourseRequirementResponse> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn delete_course_requirement(&self, _id: EntityId) -> DomainResult<()> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_course_requirements_by_course(
        &self,
        _course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirementResponse>> {
        Ok(vec![])
    }

    // --- Eligibility rules ---
    async fn create_eligibility_rule(
        &self,
        _cmd: CreateEligibilityRuleCommand,
    ) -> DomainResult<EligibilityRuleResponse> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_eligibility_rule(&self, _id: EntityId) -> DomainResult<EligibilityRuleResponse> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn list_eligibility_rules(
        &self,
        _params: EligibilityRuleListParams,
    ) -> DomainResult<PaginatedResult<EligibilityRuleResponse>> {
        Ok(PaginatedResult::new(vec![], 0, Pagination::default()))
    }

    async fn update_eligibility_rule(
        &self,
        _id: EntityId,
        _cmd: UpdateEligibilityRuleCommand,
    ) -> DomainResult<EligibilityRuleResponse> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn delete_eligibility_rule(&self, _id: EntityId) -> DomainResult<()> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_eligibility_rules_by_course(
        &self,
        _course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRuleResponse>> {
        Ok(vec![])
    }

    async fn evaluate_eligibility(
        &self,
        _student_id: EntityId,
        _course_id: EntityId,
    ) -> DomainResult<bool> {
        Ok(true)
    }
}

/// Admin manual enrollment command
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdminManualEnrollmentCommand {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: Option<EntityId>,
    pub enrollment_type: String, // "Free" or "Paid"
    pub send_credentials: bool,
    pub send_via_email: bool,
    pub send_via_whatsapp: bool,
    pub payment_verified: bool, // For cash payments
    pub payment_amount: Option<i64>,
    pub payment_reference: Option<String>,
    pub notes: Option<String>,
}

/// Admin manual enrollment response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdminManualEnrollmentResponse {
    pub enrollment_id: EntityId,
    pub username: String,
    pub temporary_password: String,
    pub email_sent: bool,
    pub whatsapp_sent: bool,
    pub credentials_generated: bool,
}

impl EnrollmentServiceImpl {
    /// Admin manually enrolls a student (for cash payments, walk-ins, etc.)
    pub async fn admin_manual_enroll(
        &self,
        cmd: AdminManualEnrollmentCommand,
    ) -> DomainResult<AdminManualEnrollmentResponse> {
        // Get student info
        // TODO: Query student from database
        let student_first_name = "John"; // placeholder
        let student_last_name = "Doe"; // placeholder
        let student_email = "student@example.com"; // placeholder
        let student_phone = "+1234567890"; // placeholder
        
        // Get course info
        let course_name = "Course Name"; // placeholder

        // Generate credentials
        let student_id_str = cmd.student_id.to_string();
        let (username, password) = self.generate_credentials(student_first_name, student_last_name, &student_id_str);

        // Create enrollment
        let enrollment = self.auto_enroll_student(
            cmd.student_id,
            cmd.course_id,
            cmd.semester_id,
        ).await?;

        let mut email_sent = false;
        let mut whatsapp_sent = false;

        // Send credentials if requested
        if cmd.send_credentials {
            if cmd.send_via_email {
                let _ = self.send_credentials_email(student_email, &username, &password, course_name).await;
                email_sent = true;
            }
            if cmd.send_via_whatsapp {
                let _ = self.send_credentials_whatsapp(student_phone, &username, &password, course_name).await;
                whatsapp_sent = true;
            }
        }

        // If payment verified (cash), mark as paid
        if cmd.payment_verified {
            // TODO: Record payment in finance system
            if let Some(amount) = cmd.payment_amount {
                // Record cash payment
            }
        }

        Ok(AdminManualEnrollmentResponse {
            enrollment_id: enrollment.id,
            username,
            temporary_password: password,
            email_sent,
            whatsapp_sent,
            credentials_generated: true,
        })
    }

    // Helper methods for student payment flow
    async fn get_student_for_credentials(&self, student_id: EntityId) -> DomainResult<StudentCredentialsInfo> {
        // TODO: Query from database
        Ok(StudentCredentialsInfo {
            id: student_id,
            email: "student@example.com".to_string(),
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            phone: Some("+1234567890".to_string()),
        })
    }

    async fn get_course_name(&self, course_id: EntityId) -> DomainResult<String> {
        // TODO: Query from database
        Ok("Course Name".to_string())
    }

    async fn store_student_credentials(&self, student_id: EntityId, username: &str, password: &str) -> DomainResult<()> {
        // TODO: Store in database (password should be hashed)
        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentCredentialsInfo {
    pub id: EntityId,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
}