//! Application State

use application::ports::*;
use infrastructure::{
    cache::RedisCache,
    email::EmailServiceImpl,
    file::S3Storage,
    repositories::*,
    sms::SmsServiceImpl,
};
use infrastructure::auth::{AuthService, JwtService, PasswordService, TokenStore};
use infrastructure::auth::{PasswordResetStore, EmailVerificationStore, RateLimiter};
use sqlx::PgPool;
use std::sync::Arc;

/// Application State
#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::PgPool,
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

    // Services
    pub auth_service: Arc<dyn AuthService>,
    pub jwt_service: Arc<dyn JwtService>,
    pub password_service: Arc<dyn PasswordService>,
    pub token_store: Arc<dyn TokenStore>,
    pub password_reset_store: Arc<dyn PasswordResetStore>,
    pub email_verification_store: Arc<dyn EmailVerificationStore>,
    pub rate_limiter: Arc<dyn RateLimiter>,

    // External services
    pub email_service: Arc<dyn EmailService>,
    pub sms_service: Arc<dyn SmsService>,
    pub file_storage: Arc<dyn FileStorage>,
}