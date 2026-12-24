use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Invalid email address: {0}")]
    InvalidEmail(String),

    #[error("Invalid password hash")]
    InvalidPasswordHash,

    #[error("Invalid phone number: {0}")]
    InvalidPhoneNumber(String),

    #[error("Invalid registration number")]
    InvalidRegistrationNumber,

    #[error("Invalid employee number")]
    InvalidEmployeeNumber,

    #[error("Invalid course code")]
    InvalidCourseCode,

    #[error("Invalid credit hours (must be 1-12)")]
    InvalidCreditHours,

    #[error("Invalid percentage (must be 0-100)")]
    InvalidPercentage,

    #[error("Invalid amount (must be positive)")]
    InvalidAmount,

    #[error("Invalid ID format: {0}")]
    InvalidId(String),

    #[error("Invalid time range: start must be before end")]
    InvalidTimeRange,

    #[error("Invalid file size")]
    InvalidFileSize,

    #[error("Invalid password hash format")]
    InvalidPasswordHashFormat,

    #[error("Entity not found: {0}")]
    EntityNotFound(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Duplicate entity: {0}")]
    DuplicateEntity(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Business rule violation: {0}")]
    BusinessRule(String),

    #[error("Invalid state transition: {0}")]
    InvalidStateTransition(String),

    #[error("Resource conflict: {0}")]
    Conflict(String),

    #[error("Concurrency conflict: {0}")]
    ConcurrencyConflict(String),

    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    #[error("File upload error: {0}")]
    FileUploadError(String),

    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),

    #[error("Token expired")]
    TokenExpired,

    #[error("Token invalid")]
    TokenInvalid,

    #[error("Insufficient permissions: {0}")]
    InsufficientPermissions(String),

    #[error("Deadline has passed")]
    DeadlinePassed,

    #[error("Examination not available")]
    ExaminationNotAvailable,

    #[error("Maximum attempts reached")]
    MaxAttemptsReached,

    #[error("Submission not allowed: {0}")]
    SubmissionNotAllowed(String),

    #[error("Grade already published")]
    GradeAlreadyPublished,

    #[error("Result not approved")]
    ResultNotApproved,

    #[error("Prerequisite not met: {0}")]
    PrerequisiteNotMet(String),

    #[error("Course capacity reached")]
    CourseCapacityReached,

    #[error("Enrollment period closed")]
    EnrollmentPeriodClosed,

    #[error("Invalid file type: {0}")]
    InvalidFileType(String),

    #[error("File size exceeds limit: {0} bytes")]
    FileSizeExceeded(u64),

    #[error("External service error: {0}")]
    ExternalService(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

pub type DomainResult<T> = Result<T, DomainError>;

impl From<validator::ValidationErrors> for DomainError {
    fn from(err: validator::ValidationErrors) -> Self {
        DomainError::Validation(err.to_string())
    }
}

impl From<std::io::Error> for DomainError {
    fn from(err: std::io::Error) -> Self {
        DomainError::Internal(err.to_string())
    }
}

impl From<chrono::ParseError> for DomainError {
    fn from(err: chrono::ParseError) -> Self {
        DomainError::Validation(err.to_string())
    }
}

impl From<url::ParseError> for DomainError {
    fn from(err: url::ParseError) -> Self {
        DomainError::Validation(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_error_display() {
        let err = DomainError::InvalidEmail("test".to_string());
        assert!(err.to_string().contains("Invalid email"));
    }
}
