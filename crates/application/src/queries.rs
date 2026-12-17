//! Application Queries - Read operations

use crate::common::{
    EntityId, CourseListParams, AssignmentListParams, ExaminationListParams, StudentListParams,
    CalendarParams, AttendanceDateRangeParams, NotificationListParams, FileListParams,
    FeeStructureListParams, InvoiceListParams, PaymentListParams, AccountListParams,
    ReceiptListParams, AuditLogListParams, UserListParams, StudentFilters, LecturerFilters,
    FacultyFilters, DepartmentFilters, ProgramFilters, CourseFilters, EnrollmentFilters,
    QuizFilters, QuizAttemptFilters, QuestionBankFilters, DeadlineFilters, ExtensionFilters,
    AttendanceFilters, NotificationFilters, InvoiceFilters, PaymentFilters, AccountFilters,
    ReceiptFilters, AuditLogFilters, FileFilters, UserFilters, Pagination, Sort,
    PaginatedResult, Transcript, StudentProgress, StudentGrade, DeadlineInfo, AcademicCalendar,
    StudentAccount,
    Student, Course, Assignment, Examination, Quiz,
    AttendanceRecord, Invoice, Notification, StoredFile,
    CourseEnrollment, Lecturer, Department, Faculty,
    AcademicEvent, Deadline, FeeStructure, Payment, Receipt,
    NotificationChannel, NotificationType, FileType,
    AcademicYear, Semester, User,
};
use domain::errors::{DomainError, DomainResult};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Query trait
#[async_trait]
pub trait Query<R>: Send + Sync {
    type Response = R;
}

/// Query bus
#[async_trait]
pub trait QueryBus: Send + Sync {
    async fn dispatch<Q, R>(&self, query: Q) -> DomainResult<R>
    where
        Q: Query<R> + Send + Sync,
        R: Send + Sync;
}

/// Query handlers
pub mod handlers {
    use super::*;

    #[async_trait]
    pub trait QueryHandler<Q, R>: Send + Sync
    where
        Q: Query<R> + Send + Sync,
        R: Send + Sync,
    {
        async fn handle(&self, query: Q) -> DomainResult<R>;
    }
}

// Query types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStudentQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCourseQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAssignmentQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetExaminationQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetQuizQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListCoursesQuery {
    pub params: CourseListParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListAssignmentsQuery {
    pub params: AssignmentListParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListExaminationsQuery {
    pub params: ExaminationListParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListStudentsQuery {
    pub params: StudentListParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStudentTranscriptQuery {
    pub student_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStudentProgressQuery {
    pub student_id: EntityId,
    pub course_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCourseGradesQuery {
    pub course_id: EntityId,
    pub semester_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStudentGradesQuery {
    pub student_id: EntityId,
    pub semester_id: Option<EntityId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUpcomingDeadlinesQuery {
    pub student_id: EntityId,
    pub days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAcademicCalendarQuery {
    pub params: CalendarParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStudentAttendanceQuery {
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub params: AttendanceDateRangeParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCourseAttendanceQuery {
    pub course_id: EntityId,
    pub params: AttendanceDateRangeParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStudentBalanceQuery {
    pub student_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetOutstandingInvoicesQuery {
    pub student_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetNotificationsQuery {
    pub params: NotificationListParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUnreadNotificationCountQuery {
    pub user_id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFileQuery {
    pub id: EntityId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListFilesQuery {
    pub params: FileListParams,
}

// Implement Query trait for each query type
impl Query<Option<User>> for GetUserQuery {
    type Response = Option<User>;
}

impl Query<Option<Student>> for GetStudentQuery {
    type Response = Option<Student>;
}

impl Query<Option<Course>> for GetCourseQuery {
    type Response = Option<Course>;
}

impl Query<Option<Assignment>> for GetAssignmentQuery {
    type Response = Option<Assignment>;
}

impl Query<Option<Examination>> for GetExaminationQuery {
    type Response = Option<Examination>;
}

impl Query<Option<Quiz>> for GetQuizQuery {
    type Response = Option<Quiz>;
}

impl Query<PaginatedResult<Course>> for ListCoursesQuery {
    type Response = PaginatedResult<Course>;
}

impl Query<PaginatedResult<Assignment>> for ListAssignmentsQuery {
    type Response = PaginatedResult<Assignment>;
}

impl Query<PaginatedResult<Examination>> for ListExaminationsQuery {
    type Response = PaginatedResult<Examination>;
}

impl Query<PaginatedResult<Student>> for ListStudentsQuery {
    type Response = PaginatedResult<Student>;
}

impl Query<Transcript> for GetStudentTranscriptQuery {
    type Response = Transcript;
}

impl Query<StudentProgress> for GetStudentProgressQuery {
    type Response = StudentProgress;
}

impl Query<Vec<StudentGrade>> for GetCourseGradesQuery {
    type Response = Vec<StudentGrade>;
}

impl Query<Vec<StudentGrade>> for GetStudentGradesQuery {
    type Response = Vec<StudentGrade>;
}

impl Query<Vec<DeadlineInfo>> for GetUpcomingDeadlinesQuery {
    type Response = Vec<DeadlineInfo>;
}

impl Query<AcademicCalendar> for GetAcademicCalendarQuery {
    type Response = AcademicCalendar;
}

impl Query<Vec<AttendanceRecord>> for GetStudentAttendanceQuery {
    type Response = Vec<AttendanceRecord>;
}

impl Query<Vec<AttendanceRecord>> for GetCourseAttendanceQuery {
    type Response = Vec<AttendanceRecord>;
}

impl Query<StudentAccount> for GetStudentBalanceQuery {
    type Response = StudentAccount;
}

impl Query<Vec<Invoice>> for GetOutstandingInvoicesQuery {
    type Response = Vec<Invoice>;
}

impl Query<PaginatedResult<Notification>> for GetNotificationsQuery {
    type Response = PaginatedResult<Notification>;
}

impl Query<u32> for GetUnreadNotificationCountQuery {
    type Response = u32;
}

impl Query<Option<StoredFile>> for GetFileQuery {
    type Response = Option<StoredFile>;
}

impl Query<PaginatedResult<StoredFile>> for ListFilesQuery {
    type Response = PaginatedResult<StoredFile>;
}