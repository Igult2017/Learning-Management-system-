//! College LMS API Server

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedQuery, ValidatedPath},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::{
    ports::*,
    services::*,
};
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    middleware,
    response::{IntoResponse, Json},
    routing::{delete, get, post, put},
    Router,
};
use axum_extra::extract::CookieJar;
use infrastructure::{
    auth::{AuthService, AuthServiceImpl, JwtService, PasswordService, TokenStore},
    cache::RedisCache,
    config::{AppConfig, AuthConfig, DatabaseConfig, RedisConfig, S3Config},
    database::{create_pool, run_migrations},
    email::EmailServiceImpl,
    file::S3Storage,
    health::HealthCheck,
    repositories::*,
    sms::SmsServiceImpl,
};
use std::{sync::Arc, time::Duration};
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
    timeout::TimeoutLayer,
    limit::RequestBodyLimitLayer,
};
use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod handlers;
mod middleware;
mod routes;
mod state;

use handlers::*;
use middleware::*;
use routes::*;
use state::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::auth::register,
        handlers::auth::login,
        handlers::auth::logout,
        handlers::auth::refresh_token,
        handlers::auth::forgot_password,
        handlers::auth::reset_password,
        handlers::auth::verify_email,
        handlers::auth::change_password,
        handlers::auth::update_profile,
        handlers::auth::get_current_user,
    ),
    components(schemas(
        api_common::responses::ApiResponse<application::services::auth::AuthResponse>,
        api_common::responses::ApiResponse<application::services::auth::UserResponse>,
        application::services::auth::RegisterCommand,
        application::services::auth::LoginCommand,
        application::services::auth::RefreshTokenCommand,
        application::services::auth::ForgotPasswordCommand,
        application::services::auth::ResetPasswordCommand,
        application::services::auth::VerifyEmailCommand,
        application::services::auth::ChangePasswordCommand,
        application::services::auth::UpdateUserCommand,
    )),
    tags(
        (name = "auth", description = "Authentication endpoints"),
    ),
    info(
        title = "College LMS API",
        version = "1.0.0",
        description = "API for College Learning Management System",
        contact(
            name = "LMS Team",
            email = "support@lms.edu"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    ),
    servers(
        (url = "http://localhost:8080/api/v1", description = "Development server"),
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,axum=info,tower_http=info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting College LMS API Server...");

    // Load configuration
    let config = AppConfig::load()?;
    info!("Configuration loaded successfully");

    // Create database pool
    let pool = create_pool(&config.database).await?;
    info!("Database connection pool created");

    // Run migrations
    run_migrations(&pool).await?;
    info!("Database migrations completed");

    // Create Redis cache
    let redis = RedisCache::new(&config.redis).await?;
    info!("Redis cache connected");

    // Create S3 storage
    let storage = S3Storage::new(&config.s3).await?;
    info!("S3 storage connected");

    // Create repositories
    let user_repo = Arc::new(UserRepositoryImpl::new(pool.clone()));
    let student_repo = Arc::new(StudentRepositoryImpl::new(pool.clone()));
    let lecturer_repo = Arc::new(LecturerRepositoryImpl::new(pool.clone()));
    let faculty_repo = Arc::new(FacultyRepositoryImpl::new(pool.clone()));
    let department_repo = Arc::new(DepartmentRepositoryImpl::new(pool.clone()));
    let program_repo = Arc::new(ProgramRepositoryImpl::new(pool.clone()));
    let academic_year_repo = Arc::new(AcademicYearRepositoryImpl::new(pool.clone()));
    let semester_repo = Arc::new(SemesterRepositoryImpl::new(pool.clone()));
    let course_repo = Arc::new(CourseRepositoryImpl::new(pool.clone()));
    let course_module_repo = Arc::new(CourseModuleRepositoryImpl::new(pool.clone()));
    let lesson_repo = Arc::new(LessonRepositoryImpl::new(pool.clone()));
    let learning_material_repo = Arc::new(LearningMaterialRepositoryImpl::new(pool.clone()));
    let lesson_progress_repo = Arc::new(LessonProgressRepositoryImpl::new(pool.clone()));
    let course_announcement_repo = Arc::new(CourseAnnouncementRepositoryImpl::new(pool.clone()));
    let assignment_repo = Arc::new(AssignmentRepositoryImpl::new(pool.clone()));
    let assignment_attachment_repo = Arc::new(AssignmentAttachmentRepositoryImpl::new(pool.clone()));
    let assignment_submission_repo = Arc::new(AssignmentSubmissionRepositoryImpl::new(pool.clone()));
    let submission_file_repo = Arc::new(SubmissionFileRepositoryImpl::new(pool.clone()));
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

    // Create services
    let auth_config = AuthConfig::from_env()?;
    let jwt_service = Arc::new(JwtService::new(auth_config.clone()));
    let password_service = Arc::new(PasswordService);
    let token_store = Arc::new(TokenStoreImpl::new(redis.clone()));
    let password_reset_store = Arc::new(PasswordResetStoreImpl::new(redis.clone()));
    let email_verification_store = Arc::new(EmailVerificationStoreImpl::new(redis.clone()));
    let rate_limiter = Arc::new(RateLimiterImpl::new(redis.clone()));

    let invoice_repo = Arc::new(InvoiceRepositoryImpl::new(pool.clone()));
    let payment_repo = Arc::new(PaymentRepositoryImpl::new(pool.clone()));
    let receipt_repo = Arc::new(ReceiptRepositoryImpl::new(pool.clone()));
    let audit_log_repo = Arc::new(AuditLogRepositoryImpl::new(pool.clone()));
    let discussion_repo = Arc::new(DiscussionRepositoryImpl::new(pool.clone()));

    // Create services
    let auth_config = AuthConfig::from_env()?;
    let jwt_service = Arc::new(JwtService::new(auth_config.clone()));
    let password_service = Arc::new(PasswordService);
    let token_store = Arc::new(TokenStoreImpl::new(redis.clone()));
    let password_reset_store = Arc::new(PasswordResetStoreImpl::new(redis.clone()));
    let email_verification_store = Arc::new(EmailVerificationStoreImpl::new(redis.clone()));
    let rate_limiter = Arc::new(RateLimiterImpl::new(redis.clone()));

    let auth_service = Arc::new(AuthServiceImpl::new(
        user_repo.clone(),
        jwt_service.clone(),
        password_service.clone(),
        token_store.clone(),
        password_reset_store.clone(),
        email_verification_store.clone(),
        auth_config,
    ));

    let discussion_service = Arc::new(DiscussionServiceImpl::new(
        discussion_repo.clone(),
    ));

    let auth_middleware = AuthMiddleware::new(jwt_service.clone(), token_store.clone());

    // Create app state
    let app_state = AppState {
        pool,
        redis,
        user_repo,
        student_repo,
        lecturer_repo,
        faculty_repo,
        department_repo,
        program_repo,
        academic_year_repo,
        semester_repo,
        course_repo,
        course_module_repo,
        lesson_repo,
        learning_material_repo,
        lesson_progress_repo,
        course_announcement_repo,
        assignment_repo,
        assignment_attachment_repo,
        assignment_submission_repo,
        examination_repo,
        examination_question_repo,
        examination_attempt_repo,
        student_answer_repo,
        quiz_repo,
        quiz_question_repo,
        quiz_attempt_repo,
        quiz_answer_repo,
        bank_question_repo,
        deadline_repo,
        deadline_extension_repo,
        attendance_repo,
        notification_repo,
        fee_structure_repo,
        student_account_repo,
        invoice_repo,
        payment_repo,
        receipt_repo,
        audit_log_repo,
        discussion_repo,
        auth_service,
        jwt_service,
        password_service,
        token_store,
        password_reset_store,
        email_verification_store,
        rate_limiter,
        discussion_service,
        email_service: Arc::new(EmailServiceImpl::new()),
        sms_service: Arc::new(SmsServiceImpl::new()),
        file_storage: Arc::new(storage),
    };

    // Build router
    let app = create_router(app_state.clone()).await;

    // Start server
    let listener = tokio::net::TcpListener::bind(&config.server.address).await?;
    info!("Server listening on {}", config.server.address);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(true);

    let middleware_stack = ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::new(Duration::from_secs(30)))
        .layer(RequestBodyLimitLayer::new(50 * 1024 * 1024)) // 50MB
        .layer(cors);

    Router::new()
        .nest("/api/v1", create_api_routes())
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/health", get(health_check))
        .route("/metrics", get(metrics))
        .layer(middleware_stack)
        .with_state(state)
}

async fn create_api_routes() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth_routes())
        .nest("/users", user_routes())
        .nest("/students", student_routes())
        .nest("/lecturers", lecturer_routes())
        .nest("/faculties", faculty_routes())
        .nest("/departments", department_routes())
        .nest("/programs", program_routes())
        .nest("/academic-years", academic_year_routes())
        .nest("/semesters", semester_routes())
        .nest("/courses", course_routes())
        .nest("/modules", module_routes())
        .nest("/lessons", lesson_routes())
        .nest("/materials", material_routes())
        .nest("/announcements", announcement_routes())
        .nest("/assignments", assignment_routes())
        .nest("/examinations", examination_routes())
        .nest("/quizzes", quiz_routes())
        .nest("/question-bank", question_bank_routes())
        .nest("/deadlines", deadline_routes())
        .nest("/calendar", calendar_routes())
        .nest("/grades", grade_routes())
        .nest("/attendance", attendance_routes())
        .nest("/finance", finance_routes())
        .nest("/notifications", notification_routes())
        .nest("/files", file_routes())
}

async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let health = HealthCheck::new(&state.pool, &state.redis).check().await;
    Json(ApiResponse::success(health))
}

async fn metrics() -> impl IntoResponse {
    // Prometheus metrics endpoint
    StatusCode::OK
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Shutdown signal received, starting graceful shutdown...");
}