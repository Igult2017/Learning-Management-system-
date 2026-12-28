//! Background Worker - Cron Jobs & Background Processing
//!
//! This worker runs periodic tasks:
//! - Deadline reminder processing (every 5 minutes)
//! - Examination reminders (every 15 minutes)
//! - Grade notifications (every hour)
//! - Announcement notifications (every 30 minutes)
//! - Deadline extension expiry checks (every hour)
//! - Notification cleanup (daily)

use application::services::{
    announcement::AnnouncementService, deadline::DeadlineService, grade::GradingService,
    notification::NotificationService,
};
use application::ports::{
    EmailVerificationStore, PasswordResetStore, RateLimiter, TokenStore,
};
use config::AppConfig;
use infrastructure::{
    auth::{
        AuthConfig, AuthServiceImpl, JwtService, PasswordService, TokenStoreImpl,
        PasswordResetStoreImpl, EmailVerificationStoreImpl, RateLimiterImpl,
    },
    cache::RedisCache,
    config::{DatabaseConfig, RedisConfig, S3Config},
    database::init_pool,
    email::EmailServiceImpl,
    health::HealthCheck,
    repositories::*,
    sms::SmsServiceImpl,
    storage::S3Storage,
};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod jobs;

use jobs::{
    BackgroundJob, AnnouncementNotificationJob, DeadlineReminderJob, ExaminationReminderJob,
    ExtensionExpiryJob, GradeNotificationJob, NotificationCleanupJob,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,worker=debug,sqlx=warn".into()),
        ))
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_file(true)
                .with_line_number(true),
        )
        .init();

    info!("Starting College LMS Background Worker...");

    // Load configuration
    let config = AppConfig::load()?;
    info!("Configuration loaded successfully");

    // Create database pool
    let db_config = infrastructure::config::DatabaseConfig {
        url: config.database.url.clone(),
        max_connections: config.database.max_connections,
        min_connections: config.database.min_connections,
        acquire_timeout_seconds: config.database.acquire_timeout_seconds,
        idle_timeout_seconds: config.database.idle_timeout_seconds,
        max_lifetime_seconds: config.database.max_lifetime_seconds,
    };
    let pool = init_pool(&db_config).await?;
    info!("Database connection pool and migrations ready");

    // Create Redis cache
    let redis_config = infrastructure::config::RedisConfig {
        url: config.redis.url.clone(),
        max_connections: config.redis.max_connections as usize,
        connection_timeout_seconds: config.redis.connection_timeout_seconds,
    };
    let redis = RedisCache::new(&redis_config).await?;
    info!("Redis cache connected");

    // Create repositories
    let user_repo = Arc::new(UserRepositoryImpl::new(pool.clone()));
    let student_repo = Arc::new(StudentRepositoryImpl::new(pool.clone()));
    let lecturer_repo = Arc::new(LecturerRepositoryImpl::new(pool.clone().into()));
    let course_repo = Arc::new(CourseRepositoryImpl::new(pool.clone()));
    let assignment_repo = Arc::new(AssignmentRepositoryImpl::new(pool.clone()));
    let assignment_attachment_repo =
        Arc::new(AssignmentAttachmentRepositoryImpl::new(pool.clone()));
    let assignment_submission_repo =
        Arc::new(AssignmentSubmissionRepositoryImpl::new(pool.clone()));
    let examination_repo = Arc::new(ExaminationRepositoryImpl::new(pool.clone()));
    let examination_question_repo = Arc::new(ExaminationQuestionRepositoryImpl::new(pool.clone()));
    let examination_attempt_repo = Arc::new(ExaminationAttemptRepositoryImpl::new(pool.clone()));
    let student_answer_repo = Arc::new(StudentAnswerRepositoryImpl::new(pool.clone()));
    let quiz_repo = Arc::new(QuizRepositoryImpl::new(pool.clone()));
    let quiz_question_repo = Arc::new(QuizQuestionRepositoryImpl::new(pool.clone()));
    let quiz_attempt_repo = Arc::new(QuizAttemptRepositoryImpl::new(pool.clone()));
    let quiz_answer_repo = Arc::new(QuizAnswerRepositoryImpl::new(pool.clone()));
    let bank_question_repo = Arc::new(BankQuestionRepositoryImpl::new(pool.clone()));
    let deadline_repo = Arc::new(DeadlineRepositoryImpl::new(pool.clone()));
    let deadline_extension_repo = Arc::new(DeadlineExtensionRepositoryImpl::new(pool.clone()));
    let attendance_repo = Arc::new(AttendanceRepositoryImpl::new(pool.clone()));
    let notification_repo = Arc::new(NotificationRepositoryImpl::new(pool.clone()));
    let fee_structure_repo = Arc::new(FeeStructureRepositoryImpl::new(pool.clone()));
    let student_account_repo = Arc::new(StudentAccountRepositoryImpl::new(pool.clone()));
    let invoice_repo = Arc::new(InvoiceRepositoryImpl::new(pool.clone()));
    let payment_repo = Arc::new(PaymentRepositoryImpl::new(pool.clone()));
    let receipt_repo = Arc::new(ReceiptRepositoryImpl::new(pool.clone()));
    let audit_log_repo = Arc::new(AuditLogRepositoryImpl::new(pool.clone()));
    let discussion_repo = Arc::new(DiscussionRepositoryImpl::new(pool.clone()));
    let grade_repo = Arc::new(GradeRepositoryImpl::new(pool.clone()));
    let announcement_repo = Arc::new(AnnouncementRepositoryImpl::new(pool.clone()));

    // Create services
    let auth_config = AuthConfig::from_env()?;
    let jwt_service = Arc::new(JwtService::new(auth_config.clone()));
    let password_service = Arc::new(PasswordService);
    let token_store = Arc::new(TokenStoreImpl::new(redis.clone()));
    let password_reset_store = Arc::new(PasswordResetStoreImpl::new(redis.clone()));
    let email_verification_store = Arc::new(EmailVerificationStoreImpl::new(redis.clone()));
    let rate_limiter = Arc::new(RateLimiterImpl::new(redis.clone()));
    let email_service = Arc::new(EmailServiceImpl::new());
    let sms_service = Arc::new(SmsServiceImpl::new());

    let auth_service = Arc::new(AuthServiceImpl::new(
        user_repo.clone(),
        jwt_service.clone(),
        password_service.clone(),
        token_store.clone(),
        password_reset_store.clone(),
        email_verification_store.clone(),
        rate_limiter.clone(),
        email_service.clone(),
        auth_config,
    ));

    let deadline_service = Arc::new(DeadlineServiceImpl::new(
        deadline_repo.clone(),
        deadline_extension_repo.clone(),
        assignment_repo.clone(),
        examination_repo.clone(),
        quiz_repo.clone(),
        course_repo.clone(),
        student_repo.clone(),
        notification_repo.clone(),
        email_service.clone(),
    ));

    let notification_service = Arc::new(NotificationServiceImpl::new(
        notification_repo.clone(),
        email_service.clone(),
        sms_service.clone(),
    ));

    let grade_service = Arc::new(GradingServiceImpl::new(
        grade_repo.clone(),
        student_repo.clone(),
        course_repo.clone(),
        assignment_repo.clone(),
        examination_repo.clone(),
        quiz_repo.clone(),
        notification_service.clone(),
    ));

    let announcement_service = Arc::new(AnnouncementServiceImpl::new(
        announcement_repo.clone(),
        course_repo.clone(),
        student_repo.clone(),
        notification_service.clone(),
    ));

    // Create jobs
    let deadline_reminder_job =
        DeadlineReminderJob::new(deadline_service.clone(), notification_service.clone());

    let examination_reminder_job =
        ExaminationReminderJob::new(deadline_service.clone(), notification_service.clone());

    let grade_notification_job =
        GradeNotificationJob::new(grade_service.clone(), notification_service.clone());

    let announcement_notification_job = AnnouncementNotificationJob::new(
        announcement_service.clone(),
        notification_service.clone(),
    );

    let extension_expiry_job =
        ExtensionExpiryJob::new(deadline_service.clone(), notification_service.clone());

    let notification_cleanup_job = NotificationCleanupJob::new(notification_repo.clone());

    info!("All jobs initialized. Starting scheduler...");

    // Spawn job tasks
    let handles = vec![
        tokio::spawn(async move {
            deadline_reminder_job.run().await;
        }),
        tokio::spawn(async move {
            examination_reminder_job.run().await;
        }),
        tokio::spawn(async move {
            grade_notification_job.run().await;
        }),
        tokio::spawn(async move {
            announcement_notification_job.run().await;
        }),
        tokio::spawn(async move {
            extension_expiry_job.run().await;
        }),
        tokio::spawn(async move {
            notification_cleanup_job.run().await;
        }),
    ];

    info!("Worker running. Press Ctrl+C to stop.");

    // Wait for shutdown signal
    tokio::signal::ctrl_c().await?;
    info!("Shutdown signal received. Stopping jobs...");

    // Jobs will stop when their intervals are dropped
    for handle in handles {
        handle.abort();
    }

    info!("Worker stopped gracefully.");
    Ok(())
}
