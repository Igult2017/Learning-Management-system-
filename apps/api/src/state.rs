//! Application State

use application::ports::*;
use application::services::discussion::DiscussionService;
use infrastructure::auth::{AuthService, JwtService, PasswordService, TokenStore};
use infrastructure::auth::{EmailVerificationStore, PasswordResetStore, RateLimiter};
use infrastructure::{
    cache::RedisCache, email::EmailServiceImpl, file::S3Storage, repositories::*,
    sms::SmsServiceImpl,
};
use sqlx::PgPool;
use std::sync::Arc;

/// Application State
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub redis: infrastructure::cache::RedisCache,

    // Repositories
    pub user_repo: Arc<dyn UserRepository>,
    pub student_repo: Arc<dyn StudentRepository>,
    pub lecturer_repo: Arc<dyn LecturerRepository>,
    pub faculty_repo: Arc<dyn FacultyRepository>,
    pub department_repo: Arc<dyn DepartmentRepository>,
    pub program_repo: Arc<dyn ProgramRepository>,
    pub academic_year_repo: Arc<dyn AcademicYearRepository>,
    pub semester_repo: Arc<dyn SemesterRepository>,
    pub course_repo: Arc<dyn CourseRepository>,
    pub course_module_repo: Arc<dyn CourseModuleRepository>,
    pub lesson_repo: Arc<dyn LessonRepository>,
    pub learning_material_repo: Arc<dyn LearningMaterialRepository>,
    pub lesson_progress_repo: Arc<dyn LessonProgressRepository>,
    pub course_announcement_repo: Arc<dyn CourseAnnouncementRepository>,
    pub assignment_repo: Arc<dyn AssignmentRepository>,
    pub assignment_attachment_repo: Arc<dyn AssignmentAttachmentRepository>,
    pub assignment_submission_repo: Arc<dyn AssignmentSubmissionRepository>,
    pub examination_repo: Arc<dyn ExaminationRepository>,
    pub examination_question_repo: Arc<dyn ExaminationQuestionRepository>,
    pub examination_attempt_repo: Arc<dyn ExaminationAttemptRepository>,
    pub student_answer_repo: Arc<dyn StudentAnswerRepository>,
    pub quiz_repo: Arc<dyn QuizRepository>,
    pub quiz_question_repo: Arc<dyn QuizQuestionRepository>,
    pub quiz_attempt_repo: Arc<dyn QuizAttemptRepository>,
    pub quiz_answer_repo: Arc<dyn QuizAnswerRepository>,
    pub bank_question_repo: Arc<dyn BankQuestionRepository>,
    pub deadline_repo: Arc<dyn DeadlineRepository>,
    pub deadline_extension_repo: Arc<dyn DeadlineExtensionRepository>,
    pub attendance_repo: Arc<dyn AttendanceRepository>,
    pub notification_repo: Arc<dyn NotificationRepository>,
    pub fee_structure_repo: Arc<dyn FeeStructureRepository>,
    pub student_account_repo: Arc<dyn StudentAccountRepository>,
    pub invoice_repo: Arc<dyn InvoiceRepository>,
    pub payment_repo: Arc<dyn PaymentRepository>,
    pub receipt_repo: Arc<dyn ReceiptRepository>,
    pub audit_log_repo: Arc<dyn AuditLogRepository>,
    pub discussion_repo: Arc<dyn DiscussionRepository>,

    // Services
    pub auth_service: Arc<dyn AuthService>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
    pub token_store: Arc<dyn TokenStore>,
    pub password_reset_store: Arc<dyn PasswordResetStore>,
    pub email_verification_store: Arc<dyn EmailVerificationStore>,
    pub rate_limiter: Arc<dyn RateLimiter>,
    pub discussion_service: Arc<dyn DiscussionService>,

    // External services
    pub email_service: Arc<dyn EmailService>,
    pub sms_service: Arc<dyn SmsService>,
    pub file_storage: Arc<dyn FileStorage>,
}

impl AppState {
    /// Helper to get user by ID
    pub async fn get_user(
        &self,
        id: domain::value_objects::EntityId,
    ) -> Result<Option<domain::entities::User>, domain::errors::DomainError> {
        self.user_repo.get_by_id(id).await
    }

    /// Helper to get student by user ID
    pub async fn get_student_by_user(
        &self,
        user_id: domain::value_objects::EntityId,
    ) -> Result<Option<domain::entities::Student>, domain::errors::DomainError> {
        self.student_repo.get_by_user_id(user_id).await
    }

    /// Helper to get lecturer by user ID
    pub async fn get_lecturer_by_user(
        &self,
        user_id: domain::value_objects::EntityId,
    ) -> Result<Option<domain::entities::Lecturer>, domain::errors::DomainError> {
        self.lecturer_repo.get_by_user_id(user_id).await
    }

    /// Check if user has permission
    pub fn has_permission(
        &self,
        user_roles: &[domain::enums::UserRole],
        permission: domain::services::auth::Permission,
    ) -> bool {
        domain::services::auth::has_permission(user_roles, permission)
    }

    /// Log audit event
    pub async fn audit_log(
        &self,
        user_id: Option<domain::value_objects::EntityId>,
        action: &str,
        entity_type: &str,
        entity_id: Option<domain::value_objects::EntityId>,
        old_values: Option<serde_json::Value>,
        new_values: Option<serde_json::Value>,
    ) -> Result<(), domain::errors::DomainError> {
        let log = domain::entities::AuditLog {
            id: domain::value_objects::EntityId::new(),
            user_id,
            action: action.to_string(),
            entity_type: entity_type.to_string(),
            entity_id,
            old_values,
            new_values,
            ip_address: None,
            user_agent: None,
            created_at: chrono::Utc::now(),
        };
        self.audit_log_repo.create(&log).await
    }
}
