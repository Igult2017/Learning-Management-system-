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
use infrastructure::repositories::{CourseRequirementRepository, EligibilityRuleRepository};
use std::sync::Arc;
use sqlx::PgPool;
use uuid::Uuid;

/// Enrollment Service Implementation
pub struct EnrollmentServiceImpl {
    pool: PgPool,
    email_service: Option<Arc<dyn crate::ports::EmailService>>,
    sms_service: Option<Arc<dyn crate::ports::SmsService>>,
    course_requirement_repo: Arc<dyn CourseRequirementRepository>,
    eligibility_rule_repo: Arc<dyn EligibilityRuleRepository>,
}

impl EnrollmentServiceImpl {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            email_service: None,
            sms_service: None,
            course_requirement_repo: Arc::new(infrastructure::repositories::CourseRequirementRepositoryImpl::new(pool.clone())),
            eligibility_rule_repo: Arc::new(infrastructure::repositories::EligibilityRuleRepositoryImpl::new(pool.clone())),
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
            course_requirement_repo: Arc::new(infrastructure::repositories::CourseRequirementRepositoryImpl::new(pool.clone())),
            eligibility_rule_repo: Arc::new(infrastructure::repositories::EligibilityRuleRepositoryImpl::new(pool.clone())),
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
        self.enrollment_repo.update_status(enrollment_id, EnrollmentStatus::Dropped).await
    }

    async fn get_enrollment(&self, id: EntityId) -> DomainResult<CourseEnrollment> {
        self.enrollment_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Enrollment not found".into()))
    }

    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        self.enrollment_repo.get_student_enrollments(student_id, semester_id).await
    }

    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        self.enrollment_repo.get_course_enrollments(course_id, semester_id).await
    }
        // TODO: Query from database
        Ok(vec![])
    }

    async fn update_enrollment_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment> {
        self.enrollment_repo.update_status(enrollment_id, status).await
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
        // TODO: Query from database - for now return mock
        Err(DomainError::NotFound("Application not found".into()))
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
        cmd: CreateCourseRequirementCommand,
    ) -> DomainResult<CourseRequirementResponse> {
        let requirement = infrastructure::repositories::CourseRequirement {
            id: EntityId::new(),
            course_id: cmd.course_id,
            requirement_type: cmd.requirement_type,
            requirement_value: cmd.requirement_value,
            is_mandatory: cmd.is_mandatory,
            description: cmd.description,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        let created = self.course_requirement_repo.create(&requirement).await?;
        Ok(CourseRequirementResponse {
            id: created.id,
            course_id: created.course_id,
            requirement_type: created.requirement_type,
            requirement_value: created.requirement_value,
            is_mandatory: created.is_mandatory,
            description: created.description,
            created_at: created.created_at,
        })
    }

    async fn get_course_requirement(&self, id: EntityId) -> DomainResult<CourseRequirementResponse> {
        let requirement = self.course_requirement_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Course requirement not found".into()))?;
        
        Ok(CourseRequirementResponse {
            id: requirement.id,
            course_id: requirement.course_id,
            requirement_type: requirement.requirement_type,
            requirement_value: requirement.requirement_value,
            is_mandatory: requirement.is_mandatory,
            description: requirement.description,
            created_at: requirement.created_at,
        })
    }

    async fn list_course_requirements(
        &self,
        params: CourseRequirementListParams,
    ) -> DomainResult<PaginatedResult<CourseRequirementResponse>> {
        let pagination = Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = self.course_requirement_repo.list(params).await?;
        let mapped: Vec<CourseRequirementResponse> = rows.data.into_iter().map(|r| CourseRequirementResponse {
            id: r.id,
            course_id: r.course_id,
            requirement_type: r.requirement_type,
            requirement_value: r.requirement_value,
            is_mandatory: r.is_mandatory,
            description: r.description,
            created_at: r.created_at,
        }).collect();

        Ok(PaginatedResult::new(mapped, rows.total, pagination))
    }

    async fn update_course_requirement(
        &self,
        id: EntityId,
        cmd: UpdateCourseRequirementCommand,
    ) -> DomainResult<CourseRequirementResponse> {
        let mut requirement = self.course_requirement_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Course requirement not found".into()))?;

        if let Some(req_type) = cmd.requirement_type {
            requirement.requirement_type = req_type;
        }
        if let Some(req_value) = cmd.requirement_value {
            requirement.requirement_value = req_value;
        }
        if let Some(mandatory) = cmd.is_mandatory {
            requirement.is_mandatory = mandatory;
        }
        if let Some(desc) = cmd.description {
            requirement.description = desc;
        }

        requirement.updated_at = Utc::now();
        requirement.version += 1;

        let updated = self.course_requirement_repo.update(&requirement).await?;
        
        Ok(CourseRequirementResponse {
            id: updated.id,
            course_id: updated.course_id,
            requirement_type: updated.requirement_type,
            requirement_value: updated.requirement_value,
            is_mandatory: updated.is_mandatory,
            description: updated.description,
            created_at: updated.created_at,
        })
    }

    async fn delete_course_requirement(&self, id: EntityId) -> DomainResult<()> {
        self.course_requirement_repo.delete(id).await
    }

    async fn get_course_requirements_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirementResponse>> {
        let requirements = self.course_requirement_repo.get_course_requirements(course_id).await?;
        
        Ok(requirements.into_iter().map(|r| CourseRequirementResponse {
            id: r.id,
            course_id: r.course_id,
            requirement_type: r.requirement_type,
            requirement_value: r.requirement_value,
            is_mandatory: r.is_mandatory,
            description: r.description,
            created_at: r.created_at,
        }).collect())
    }

    async fn delete_eligibility_rule(&self, id: EntityId) -> DomainResult<()> {
        self.eligibility_rule_repo.delete(id).await
    }

    // --- Eligibility rules ---
    async fn create_eligibility_rule(
        &self,
        cmd: CreateEligibilityRuleCommand,
    ) -> DomainResult<EligibilityRuleResponse> {
        let rule = infrastructure::repositories::EligibilityRule {
            id: EntityId::new(),
            course_id: cmd.course_id,
            rule_type: cmd.rule_type,
            rule_value: cmd.rule_value,
            is_required: cmd.is_required,
            description: cmd.description,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        let created = self.eligibility_rule_repo.create(&rule).await?;
        Ok(EligibilityRuleResponse {
            id: created.id,
            course_id: created.course_id,
            rule_type: created.rule_type,
            rule_value: created.rule_value,
            is_required: created.is_required,
            description: created.description,
            created_at: created.created_at,
        })
    }

    async fn get_eligibility_rule(&self, id: EntityId) -> DomainResult<EligibilityRuleResponse> {
        let rule = self.eligibility_rule_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Eligibility rule not found".into()))?;
        
        Ok(EligibilityRuleResponse {
            id: rule.id,
            course_id: rule.course_id,
            rule_type: rule.rule_type,
            rule_value: rule.rule_value,
            is_required: rule.is_required,
            description: rule.description,
            created_at: rule.created_at,
        })
    }

    async fn list_eligibility_rules(
        &self,
        params: EligibilityRuleListParams,
    ) -> DomainResult<PaginatedResult<EligibilityRuleResponse>> {
        let pagination = Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let rows = self.eligibility_rule_repo.list(params).await?;
        let mapped: Vec<EligibilityRuleResponse> = rows.data.into_iter().map(|r| EligibilityRuleResponse {
            id: r.id,
            course_id: r.course_id,
            rule_type: r.rule_type,
            rule_value: r.rule_value,
            is_required: r.is_required,
            description: r.description,
            created_at: r.created_at,
        }).collect();

        Ok(PaginatedResult::new(mapped, rows.total, pagination))
    }

    async fn update_eligibility_rule(
        &self,
        id: EntityId,
        cmd: UpdateEligibilityRuleCommand,
    ) -> DomainResult<EligibilityRuleResponse> {
        let mut rule = self.eligibility_rule_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Eligibility rule not found".into()))?;

        if let Some(rule_type) = cmd.rule_type {
            rule.rule_type = rule_type;
        }
        if let Some(rule_value) = cmd.rule_value {
            rule.rule_value = rule_value;
        }
        if let Some(required) = cmd.is_required {
            rule.is_required = required;
        }
        if let Some(desc) = cmd.description {
            rule.description = desc;
        }

        rule.updated_at = Utc::now();
        rule.version += 1;

        let updated = self.eligibility_rule_repo.update(&rule).await?;
        
        Ok(EligibilityRuleResponse {
            id: updated.id,
            course_id: updated.course_id,
            rule_type: updated.rule_type,
            rule_value: updated.rule_value,
            is_required: updated.is_required,
            description: updated.description,
            created_at: updated.created_at,
        })
    }

    async fn delete_eligibility_rule(&self, id: EntityId) -> DomainResult<()> {
        self.eligibility_rule_repo.delete(id).await
    }

    async fn get_eligibility_rules_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRuleResponse>> {
        let rules = self.eligibility_rule_repo.get_course_rules(course_id).await?;
        
        Ok(rules.into_iter().map(|r| EligibilityRuleResponse {
            id: r.id,
            course_id: r.course_id,
            rule_type: r.rule_type,
            rule_value: r.rule_value,
            is_required: r.is_required,
            description: r.description,
            created_at: r.created_at,
        }).collect())
    }

    async fn evaluate_eligibility(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool> {
        // Check all eligibility rules for the course
        let rules = self.eligibility_rule_repo.get_course_rules(course_id).await?;
        
        for rule in rules {
            if !rule.is_required {
                continue;
            }
            
            // Evaluate rule based on type
            let meets_rule = match rule.rule_type.as_str() {
                "prerequisite_course" => {
                    // Check if student has completed prerequisite course
                    // rule_value would be the prerequisite course ID
                    if let Ok(prereq_id) = rule.rule_value.parse::<uuid::Uuid>() {
                        let enrollments = self.enrollment_repo.get_student_enrollments(student_id, None).await?;
                        enrollments.iter().any(|e| e.course_id.to_string() == prereq_id.to_string() && e.status == EnrollmentStatus::Completed)
                    } else {
                        false
                    }
                }
                "min_gpa" => {
                    // Check if student meets minimum GPA
                    if let Ok(min_gpa) = rule.rule_value.parse::<f32>() {
                        let transcript = self.get_student_transcript(student_id).await?;
                        transcript.cumulative_gpa >= min_gpa
                    } else {
                        false
                    }
                }
                "min_credits" => {
                    // Check if student has minimum credits
                    if let Ok(min_credits) = rule.rule_value.parse::<i32>() {
                        let transcript = self.get_student_transcript(student_id).await?;
                        transcript.total_credits_earned >= min_credits
                    } else {
                        false
                    }
                }
                _ => true, // Unknown rule type - allow
            };
            
            if !meets_rule {
                return Ok(false);
            }
        }
        
        Ok(true)
    }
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