//! Authentication and Authorization Services

use crate::common::{Email, EntityId, PasswordHash, PhoneNumber, User, UserRole, UserStatus};
use argon2::{
    password_hash::{
        rand_core::OsRng, PasswordHash as Argon2PasswordHash, PasswordHasher, PasswordVerifier,
        SaltString,
    },
    Argon2,
};
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use domain::{
    enums::*,
    errors::{DomainError, DomainResult},
    value_objects::*,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation};
use std::collections::HashMap;
use uuid::Uuid;

/// JWT Claims
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: String, // User ID
    pub email: String,
    pub role: UserRole,
    pub exp: i64,    // Expiration timestamp
    pub iat: i64,    // Issued at timestamp
    pub jti: String, // JWT ID
}

/// Auth configuration
#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration: i64,     // Seconds
    pub refresh_expiration: i64, // Seconds
    pub max_failed_attempts: u32,
    pub lockout_duration_minutes: i64,
    pub password_min_length: usize,
    pub require_email_verification: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "change-me-in-production".to_string(),
            jwt_expiration: 86400,      // 24 hours
            refresh_expiration: 604800, // 7 days
            max_failed_attempts: 5,
            lockout_duration_minutes: 15,
            password_min_length: 8,
            require_email_verification: true,
        }
    }
}

/// Authentication Service
#[async_trait]
pub trait AuthService: Send + Sync {
    async fn register(&self, cmd: RegisterCommand) -> DomainResult<AuthResponse>;
    async fn login(&self, cmd: LoginCommand) -> DomainResult<AuthResponse>;
    async fn refresh_token(&self, refresh_token: String) -> DomainResult<AuthResponse>;
    async fn logout(&self, user_id: EntityId) -> DomainResult<()>;
    async fn forgot_password(&self, cmd: ForgotPasswordCommand) -> DomainResult<()>;
    async fn reset_password(&self, cmd: ResetPasswordCommand) -> DomainResult<()>;
    async fn verify_email(&self, token: String) -> DomainResult<()>;
    async fn change_password(
        &self,
        user_id: EntityId,
        cmd: ChangePasswordCommand,
    ) -> DomainResult<()>;
    async fn get_current_user(&self, token: &str) -> DomainResult<User>;
    async fn validate_token(&self, token: &str) -> DomainResult<Claims>;
    async fn update_user(&self, user_id: EntityId, cmd: UpdateUserCommand) -> DomainResult<User>;
}

/// Authorization Service
#[async_trait]
pub trait AuthorizationService: Send + Sync {
    async fn check_permission(
        &self,
        user_id: EntityId,
        permission: Permission,
    ) -> DomainResult<bool>;
    async fn get_user_permissions(&self, user_id: EntityId) -> DomainResult<Vec<Permission>>;
    async fn assign_role(&self, user_id: EntityId, role: UserRole) -> DomainResult<()>;
    async fn revoke_role(&self, user_id: EntityId, role: UserRole) -> DomainResult<()>;
}

/// Permissions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Permission {
    // User management
    UserCreate,
    UserRead,
    UserUpdate,
    UserDelete,
    UserList,

    // Student management
    StudentCreate,
    StudentRead,
    StudentUpdate,
    StudentDelete,
    StudentList,
    StudentEnroll,
    StudentDrop,

    // Lecturer management
    LecturerCreate,
    LecturerRead,
    LecturerUpdate,
    LecturerDelete,
    LecturerList,
    LecturerAssign,

    // Academic administration
    DepartmentCreate,
    DepartmentRead,
    DepartmentUpdate,
    DepartmentDelete,
    ProgramCreate,
    ProgramRead,
    ProgramUpdate,
    ProgramDelete,
    AcademicYearCreate,
    AcademicYearRead,
    AcademicYearUpdate,
    AcademicYearDelete,
    SemesterCreate,
    SemesterRead,
    SemesterUpdate,
    CourseCreate,
    CourseRead,
    CourseUpdate,
    CourseDelete,
    CoursePublish,

    // Enrollment
    EnrollmentCreate,
    EnrollmentRead,
    EnrollmentUpdate,
    EnrollmentDelete,
    EnrollmentApprove,

    // Course content
    ModuleCreate,
    ModuleRead,
    ModuleUpdate,
    ModuleDelete,
    LessonCreate,
    LessonRead,
    LessonUpdate,
    LessonDelete,
    MaterialCreate,
    MaterialRead,
    MaterialUpdate,
    MaterialDelete,

    // Assignments
    AssignmentCreate,
    AssignmentRead,
    AssignmentUpdate,
    AssignmentDelete,
    AssignmentPublish,
    AssignmentGrade,
    AssignmentSubmit,

    // Examinations
    ExaminationCreate,
    ExaminationRead,
    ExaminationUpdate,
    ExaminationDelete,
    ExaminationPublish,
    ExaminationGrade,
    ExaminationAttempt,

    // Quizzes
    QuizCreate,
    QuizRead,
    QuizUpdate,
    QuizDelete,
    QuizPublish,
    QuizAttempt,

    // Deadlines
    DeadlineCreate,
    DeadlineRead,
    DeadlineUpdate,
    DeadlineDelete,
    DeadlineExtend,

    // Grades
    GradeRead,
    GradeUpdate,
    GradePublish,
    GradeApprove,

    // Attendance
    AttendanceRecord,
    AttendanceRead,
    AttendanceReport,

    // Announcements
    AnnouncementCreate,
    AnnouncementRead,
    AnnouncementUpdate,
    AnnouncementDelete,
    AnnouncementPublish,

    // Notifications
    NotificationRead,
    NotificationCreate,
    NotificationUpdate,
    NotificationDelete,

    // Files / library
    FileRead,
    FileUpload,
    FileUpdate,
    FileDelete,

    // Calendar
    CalendarRead,
    CalendarCreate,
    CalendarUpdate,
    CalendarDelete,

    // Question bank
    QuestionBankRead,
    QuestionBankCreate,
    QuestionBankUpdate,
    QuestionBankDelete,

    // Finance / billing reads
    FeeStructureDelete,
    InvoiceRead,
    PaymentRead,

    // Content publishing / completion / grading extras
    LessonPublish,
    LessonComplete,
    ModulePublish,
    QuizGrade,
    SemesterDelete,

    // Finance
    FeeStructureCreate,
    FeeStructureRead,
    FeeStructureUpdate,
    InvoiceGenerate,
    PaymentRecord,
    PaymentRefund,
    FinanceReport,

    // Reports
    ReportGenerate,
    ReportRead,
    AnalyticsView,

    // Instructor Communication
    InstructorCommunicationRead,
    InstructorCommunicationCreate,
    InstructorCommunicationUpdate,
    InstructorCommunicationDelete,

    // Worker
    WorkerRead,
    WorkerUpdate,
    WorkerDashboardView,
    WorkerTaskView,
    WorkerScheduleView,

    // System
    SystemConfig,
    AuditLogRead,
    UserManagement,
    RoleManagement,
}

/// Role-based permissions mapping
pub fn role_permissions(role: UserRole) -> Vec<Permission> {
    match role {
        UserRole::SystemAdmin => vec![
            Permission::UserCreate,
            Permission::UserRead,
            Permission::UserUpdate,
            Permission::UserDelete,
            Permission::UserList,
            Permission::StudentCreate,
            Permission::StudentRead,
            Permission::StudentUpdate,
            Permission::StudentDelete,
            Permission::StudentList,
            Permission::StudentEnroll,
            Permission::StudentDrop,
            Permission::LecturerCreate,
            Permission::LecturerRead,
            Permission::LecturerUpdate,
            Permission::LecturerDelete,
            Permission::LecturerList,
            Permission::LecturerAssign,
            Permission::DepartmentCreate,
            Permission::DepartmentRead,
            Permission::DepartmentUpdate,
            Permission::DepartmentDelete,
            Permission::ProgramCreate,
            Permission::ProgramRead,
            Permission::ProgramUpdate,
            Permission::ProgramDelete,
            Permission::AcademicYearCreate,
            Permission::AcademicYearRead,
            Permission::AcademicYearUpdate,
            Permission::SemesterCreate,
            Permission::SemesterRead,
            Permission::SemesterUpdate,
            Permission::CourseCreate,
            Permission::CourseRead,
            Permission::CourseUpdate,
            Permission::CourseDelete,
            Permission::CoursePublish,
            Permission::EnrollmentCreate,
            Permission::EnrollmentRead,
            Permission::EnrollmentUpdate,
            Permission::EnrollmentDelete,
            Permission::EnrollmentApprove,
            Permission::ModuleCreate,
            Permission::ModuleRead,
            Permission::ModuleUpdate,
            Permission::ModuleDelete,
            Permission::LessonCreate,
            Permission::LessonRead,
            Permission::LessonUpdate,
            Permission::LessonDelete,
            Permission::MaterialCreate,
            Permission::MaterialRead,
            Permission::MaterialUpdate,
            Permission::MaterialDelete,
            Permission::AssignmentCreate,
            Permission::AssignmentRead,
            Permission::AssignmentUpdate,
            Permission::AssignmentDelete,
            Permission::AssignmentPublish,
            Permission::AssignmentGrade,
            Permission::AssignmentSubmit,
            Permission::ExaminationCreate,
            Permission::ExaminationRead,
            Permission::ExaminationUpdate,
            Permission::ExaminationDelete,
            Permission::ExaminationPublish,
            Permission::ExaminationGrade,
            Permission::ExaminationAttempt,
            Permission::QuizCreate,
            Permission::QuizRead,
            Permission::QuizUpdate,
            Permission::QuizDelete,
            Permission::QuizPublish,
            Permission::QuizAttempt,
            Permission::DeadlineCreate,
            Permission::DeadlineRead,
            Permission::DeadlineUpdate,
            Permission::DeadlineDelete,
            Permission::DeadlineExtend,
            Permission::GradeRead,
            Permission::GradeUpdate,
            Permission::GradePublish,
            Permission::GradeApprove,
            Permission::AttendanceRecord,
            Permission::AttendanceRead,
            Permission::AttendanceReport,
            Permission::FeeStructureCreate,
            Permission::FeeStructureRead,
            Permission::FeeStructureUpdate,
            Permission::InvoiceGenerate,
            Permission::PaymentRecord,
            Permission::PaymentRefund,
            Permission::FinanceReport,
            Permission::ReportGenerate,
            Permission::ReportRead,
            Permission::AnalyticsView,
            Permission::SystemConfig,
            Permission::AuditLogRead,
            Permission::UserManagement,
            Permission::RoleManagement,
        ],
        UserRole::CollegePrincipal => vec![
            Permission::UserRead,
            Permission::UserList,
            Permission::StudentRead,
            Permission::StudentList,
            Permission::LecturerRead,
            Permission::LecturerList,
            Permission::LecturerAssign,
            Permission::DepartmentRead,
            Permission::ProgramRead,
            Permission::AcademicYearRead,
            Permission::SemesterRead,
            Permission::CourseRead,
            Permission::CoursePublish,
            Permission::EnrollmentRead,
            Permission::EnrollmentApprove,
            Permission::AssignmentRead,
            Permission::AssignmentGrade,
            Permission::ExaminationRead,
            Permission::ExaminationGrade,
            Permission::QuizRead,
            Permission::GradeRead,
            Permission::GradePublish,
            Permission::GradeApprove,
            Permission::AttendanceRead,
            Permission::AttendanceReport,
            Permission::FinanceReport,
            Permission::ReportGenerate,
            Permission::ReportRead,
            Permission::AnalyticsView,
        ],
        UserRole::Registrar => vec![
            Permission::StudentCreate,
            Permission::StudentRead,
            Permission::StudentUpdate,
            Permission::StudentList,
            Permission::StudentEnroll,
            Permission::StudentDrop,
            Permission::EnrollmentCreate,
            Permission::EnrollmentRead,
            Permission::EnrollmentUpdate,
            Permission::EnrollmentApprove,
            Permission::CourseRead,
            Permission::CoursePublish,
            Permission::AcademicYearRead,
            Permission::SemesterRead,
            Permission::GradeRead,
            Permission::GradePublish,
            Permission::AttendanceRead,
            Permission::AttendanceReport,
            Permission::ReportGenerate,
            Permission::ReportRead,
        ],
        UserRole::HeadOfDepartment => vec![
            Permission::StudentRead,
            Permission::StudentList,
            Permission::LecturerRead,
            Permission::LecturerList,
            Permission::LecturerAssign,
            Permission::CourseRead,
            Permission::CourseUpdate,
            Permission::CoursePublish,
            Permission::EnrollmentRead,
            Permission::EnrollmentApprove,
            Permission::ModuleRead,
            Permission::LessonRead,
            Permission::MaterialRead,
            Permission::AssignmentRead,
            Permission::AssignmentGrade,
            Permission::ExaminationRead,
            Permission::ExaminationGrade,
            Permission::QuizRead,
            Permission::GradeRead,
            Permission::GradePublish,
            Permission::AttendanceRead,
            Permission::AttendanceReport,
            Permission::ReportGenerate,
            Permission::ReportRead,
        ],
        UserRole::Lecturer => vec![
            Permission::StudentRead,
            Permission::StudentList,
            Permission::CourseRead,
            Permission::ModuleCreate,
            Permission::ModuleRead,
            Permission::ModuleUpdate,
            Permission::LessonCreate,
            Permission::LessonRead,
            Permission::LessonUpdate,
            Permission::MaterialCreate,
            Permission::MaterialRead,
            Permission::MaterialUpdate,
            Permission::AssignmentCreate,
            Permission::AssignmentRead,
            Permission::AssignmentUpdate,
            Permission::AssignmentPublish,
            Permission::AssignmentGrade,
            Permission::ExaminationCreate,
            Permission::ExaminationRead,
            Permission::ExaminationUpdate,
            Permission::ExaminationPublish,
            Permission::ExaminationGrade,
            Permission::QuizCreate,
            Permission::QuizRead,
            Permission::QuizUpdate,
            Permission::QuizPublish,
            Permission::DeadlineCreate,
            Permission::DeadlineRead,
            Permission::DeadlineUpdate,
            Permission::DeadlineExtend,
            Permission::GradeRead,
            Permission::GradeUpdate,
            Permission::AttendanceRecord,
            Permission::AttendanceRead,
            Permission::ReportGenerate,
            Permission::InstructorCommunicationRead,
            Permission::InstructorCommunicationCreate,
            Permission::InstructorCommunicationUpdate,
            Permission::InstructorCommunicationDelete,
        ],
        UserRole::Student => vec![
            Permission::CourseRead,
            Permission::ModuleRead,
            Permission::LessonRead,
            Permission::MaterialRead,
            Permission::AssignmentRead,
            Permission::AssignmentSubmit,
            Permission::ExaminationRead,
            Permission::ExaminationAttempt,
            Permission::QuizRead,
            Permission::QuizAttempt,
            Permission::DeadlineRead,
            Permission::GradeRead,
            Permission::AttendanceRead,
            Permission::AnnouncementRead,
            Permission::NotificationRead,
            Permission::FileRead,
            Permission::CalendarRead,
            Permission::QuestionBankRead,
        ],
        UserRole::FinanceOfficer => vec![
            Permission::StudentRead,
            Permission::StudentList,
            Permission::FeeStructureCreate,
            Permission::FeeStructureRead,
            Permission::FeeStructureUpdate,
            Permission::InvoiceGenerate,
            Permission::PaymentRecord,
            Permission::PaymentRefund,
            Permission::FinanceReport,
            Permission::ReportGenerate,
            Permission::ReportRead,
        ],
        UserRole::Worker => vec![
            Permission::WorkerRead,
            Permission::WorkerUpdate,
            Permission::WorkerDashboardView,
            Permission::WorkerTaskView,
            Permission::WorkerScheduleView,
            Permission::CourseRead,
            Permission::ModuleRead,
            Permission::LessonRead,
            Permission::MaterialRead,
            Permission::AssignmentRead,
            Permission::ExaminationRead,
            Permission::QuizRead,
            Permission::DeadlineRead,
            Permission::GradeRead,
            Permission::AttendanceRead,
            Permission::AnnouncementRead,
            Permission::NotificationRead,
            Permission::FileRead,
            Permission::CalendarRead,
        ],
        _ => vec![],
    }
}

/// Check if user has permission
pub fn has_permission(user_roles: &[UserRole], permission: Permission) -> bool {
    for role in user_roles {
        if role_permissions(*role).contains(&permission) {
            return true;
        }
    }
    false
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RegisterCommand {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LoginCommand {
    pub email: String,
    pub password: String,
    pub remember_me: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ForgotPasswordCommand {
    pub email: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResetPasswordCommand {
    pub token: String,
    pub new_password: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChangePasswordCommand {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateUserCommand {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub profile_image: Option<String>,
}

/// Responses
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AuthResponse {
    pub user: UserResponse,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: UserRole,
    pub status: UserStatus,
    pub email_verified: bool,
}

/// Token storage port
#[async_trait]
pub trait TokenStore: Send + Sync {
    async fn store_refresh_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> DomainResult<()>;
    async fn validate_refresh_token(&self, token: &str) -> DomainResult<EntityId>;
    async fn revoke_refresh_token(&self, token: &str) -> DomainResult<()>;
    async fn revoke_all_user_tokens(&self, user_id: EntityId) -> DomainResult<()>;
}

/// Password reset token store
#[async_trait]
pub trait PasswordResetStore: Send + Sync {
    async fn store_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> DomainResult<()>;
    async fn validate_token(&self, token: &str) -> DomainResult<EntityId>;
    async fn consume_token(&self, token: &str) -> DomainResult<()>;
}

/// Email verification store
#[async_trait]
pub trait EmailVerificationStore: Send + Sync {
    async fn store_token(
        &self,
        user_id: EntityId,
        token: String,
        expires_at: DateTime<Utc>,
    ) -> DomainResult<()>;
    async fn validate_token(&self, token: &str) -> DomainResult<EntityId>;
    async fn consume_token(&self, token: &str) -> DomainResult<()>;
}

/// JWT Token Service
pub struct JwtService {
    config: AuthConfig,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtService {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(config.jwt_secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            config,
        }
    }

    pub fn generate_access_token(&self, user: &User) -> DomainResult<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.config.jwt_expiration);
        let jti = Uuid::new_v4().to_string();

        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email.to_string(),
            role: user.role,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| DomainError::Internal(format!("Failed to generate token: {}", e)))
    }

    pub fn generate_refresh_token(&self, user_id: EntityId) -> DomainResult<String> {
        let now = Utc::now();
        let exp = now + Duration::seconds(self.config.refresh_expiration);
        let jti = Uuid::new_v4().to_string();

        let claims = Claims {
            sub: user_id.to_string(),
            email: String::new(),
            role: UserRole::Student,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            jti,
        };

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| DomainError::Internal(format!("Failed to generate refresh token: {}", e)))
    }

    pub fn validate_token(&self, token: &str) -> DomainResult<Claims> {
        let mut validation = Validation::default();
        validation.validate_exp = true;

        let token_data: TokenData<Claims> = decode(token, &self.decoding_key, &validation)
            .map_err(|e| DomainError::TokenInvalid)?;

        Ok(token_data.claims)
    }
}

/// Password hashing service
pub struct PasswordService;

impl PasswordService {
    pub fn hash_password(password: &str) -> DomainResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| DomainError::Internal(format!("Failed to hash password: {}", e)))?;
        Ok(password_hash.to_string())
    }

    pub fn verify_password(password: &str, hash: &str) -> DomainResult<bool> {
        let parsed_hash = Argon2PasswordHash::new(hash)
            .map_err(|e| DomainError::Internal(format!("Invalid hash format: {}", e)))?;
        let argon2 = Argon2::default();
        Ok(argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }

    pub fn validate_strength(password: &str, min_length: usize) -> DomainResult<()> {
        if password.len() < min_length {
            return Err(DomainError::Validation(format!(
                "Password must be at least {} characters",
                min_length
            )));
        }
        // Add more strength checks if needed
        Ok(())
    }
}
