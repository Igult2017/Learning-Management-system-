//! Application Ports - Repository interfaces and external service contracts

use crate::common::{
    EntityId,
    User, UserRole, Email, PasswordHash, PhoneNumber,
    UserStatus, Pagination, Sort, PaginatedResult,
    UserListParams, UserFilters,
    Student, StudentListParams, StudentFilters, RegistrationNumber,
    Lecturer, LecturerListParams, LecturerFilters, EmployeeNumber,
    Course, CourseListParams, CourseFilters, CourseCode, CreditHours,
    Faculty, FacultyListParams, FacultyFilters,
    Department, DepartmentListParams, DepartmentFilters,
    Program, ProgramListParams, ProgramFilters,
    CourseEnrollment, EnrollmentListParams, EnrollmentFilters, EnrollmentStatus,
    Assignment, AssignmentListParams, AssignmentFilters, AssignmentStatus,
    Submission, SubmissionListParams, SubmissionFilters, SubmissionStatus,
    Examination, ExaminationListParams, ExaminationFilters, ExaminationStatus,
    Attempt, AttemptListParams, AttemptFilters, AttemptStatus,
    Quiz, QuizListParams, QuizFilters, QuizStatus,
    QuestionBank, QuestionBankListParams, QuestionBankFilters,
    Deadline, DeadlineListParams, DeadlineFilters, DeadlineType,
    DeadlineExtension, ExtensionListParams, ExtensionFilters, DeadlineExtensionStatus,
    AttendanceRecord, AttendanceListParams, AttendanceFilters, AttendanceStatus,
    Notification, NotificationListParams, NotificationFilters, NotificationType,
    FeeStructure, FeeStructureListParams, FeeStructureFilters, FeeType,
    Invoice, InvoiceListParams, InvoiceFilters, PaymentStatus,
    Payment, PaymentListParams, PaymentFilters, PaymentMethod,
    StudentAccount, AccountListParams, AccountFilters, AccountStatus,
    Receipt, ReceiptListParams, ReceiptFilters,
    AuditLog, AuditLogListParams, AuditLogFilters,
    AcademicEvent, CalendarParams, CalendarEventType, AcademicCalendar,
    BankQuestion, QuestionBankListParams, QuestionBankFilters, QuestionType, QuestionDifficulty,
    StoredFile, FileListParams, FileFilters, FileType,
    UserRole, UserStatus, Email, PasswordHash, PhoneNumber,
    Pagination, Sort, PaginatedResult,
    EntityId,
    Percentage, Money, CourseCode, CreditHours, RegistrationNumber, EmployeeNumber,
    AcademicYear, AcademicYearStatus, Semester, SemesterType,
    CourseStatus, CourseType, CourseLevel, AssignmentStatus, SubmissionStatus,
    ExaminationStatus, AttemptStatus, QuizStatus, QuestionType, AttendanceStatus,
    FeeType, PaymentStatus, PaymentMethod, DeadlineType, NotificationType,
    FileType, QuizType, AssignmentType, DegreeType, EmploymentStatus,
    AcademicTitle, ResultApprovalStatus, GradeLetter, Grade,
    CalendarEventType, DeadlineExtensionStatus, QuestionDifficulty, MaterialType,
    LessonProgressStatus, AccountStatus, FacultyStatus, ProgramType,
};
use domain::errors::{DomainError, DomainResult};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// User Repository Port
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &User) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<User>>;
    async fn get_by_email(&self, email: &Email) -> DomainResult<Option<User>>;
    async fn update(&self, user: &User) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: UserListParams) -> DomainResult<PaginatedResult<User>>;
    async fn get_by_role(&self, role: UserRole) -> DomainResult<Vec<User>>;
    async fn count(&self) -> DomainResult<u64>;
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserListParams {
    pub pagination: Pagination,
    pub filters: UserFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserFilters {
    pub search: Option<String>,
    pub role: Option<UserRole>,
    pub status: Option<UserStatus>,
    pub email_verified: Option<bool>,
}

/// Student Repository Port
#[async_trait]
pub trait StudentRepository: Send + Sync {
    async fn create(&self, student: &Student) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Student>>;
    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Student>>;
    async fn get_by_registration(&self, reg_number: &RegistrationNumber) -> DomainResult<Option<Student>>;
    async fn update(&self, student: &Student) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: StudentListParams) -> DomainResult<PaginatedResult<Student>>;
    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Student>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Student>>;
}

/// Lecturer Repository Port
#[async_trait]
pub trait LecturerRepository: Send + Sync {
    async fn create(&self, lecturer: &Lecturer) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Lecturer>>;
    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Lecturer>>;
    async fn get_by_employee_number(&self, emp_number: &EmployeeNumber) -> DomainResult<Option<Lecturer>>;
    async fn update(&self, lecturer: &Lecturer) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: LecturerListParams) -> DomainResult<PaginatedResult<Lecturer>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Lecturer>>;
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LecturerListParams {
    pub pagination: Pagination,
    pub filters: LecturerFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LecturerFilters {
    pub search: Option<String>,
    pub department_id: Option<EntityId>,
    pub employment_status: Option<EmploymentStatus>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyListParams {
    pub pagination: Pagination,
    pub filters: FacultyFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacultyFilters {
    pub search: Option<String>,
    pub status: Option<FacultyStatus>,
}

/// Department Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentListParams {
    pub pagination: Pagination,
    pub filters: DepartmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DepartmentFilters {
    pub search: Option<String>,
    pub faculty_id: Option<EntityId>,
    pub has_head: Option<bool>,
}

/// Program Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramListParams {
    pub pagination: Pagination,
    pub filters: ProgramFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProgramFilters {
    pub search: Option<String>,
    pub department_id: Option<EntityId>,
    pub program_type: Option<ProgramType>,
}

/// Course Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseListParams {
    pub pagination: Pagination,
    pub filters: CourseFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CourseFilters {
    pub search: Option<String>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub semester_id: Option<EntityId>,
    pub status: Option<CourseStatus>,
    pub lecturer_id: Option<EntityId>,
}

/// Enrollment Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrollmentListParams {
    pub pagination: Pagination,
    pub filters: EnrollmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrollmentFilters {
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub status: Option<EnrollmentStatus>,
    pub semester_id: Option<EntityId>,
}

/// Student Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentListParams {
    pub pagination: Pagination,
    pub filters: StudentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StudentFilters {
    pub search: Option<String>,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub enrollment_status: Option<EnrollmentStatus>,
    pub academic_year_id: Option<EntityId>,
}

/// Assignment Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssignmentListParams {
    pub pagination: Pagination,
    pub filters: AssignmentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssignmentFilters {
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<AssignmentStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Assignment Submission Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubmissionListParams {
    pub pagination: Pagination,
    pub filters: SubmissionFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SubmissionFilters {
    pub student_id: Option<EntityId>,
    pub assignment_id: Option<EntityId>,
    pub status: Option<SubmissionStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Examination Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExaminationListParams {
    pub pagination: Pagination,
    pub filters: ExaminationFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExaminationFilters {
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<ExaminationStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Examination Attempt Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttemptListParams {
    pub pagination: Pagination,
    pub filters: AttemptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttemptFilters {
    pub student_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub status: Option<AttemptStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Quiz Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizListParams {
    pub pagination: Pagination,
    pub filters: QuizFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizFilters {
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub quiz_type: Option<QuizType>,
    pub status: Option<QuizStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Quiz Attempt Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttemptListParams {
    pub pagination: Pagination,
    pub filters: QuizAttemptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuizAttemptFilters {
    pub student_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub status: Option<AttemptStatus>,
}

/// Question Bank Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionBankListParams {
    pub pagination: Pagination,
    pub filters: QuestionBankFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestionBankFilters {
    pub question_type: Option<QuestionType>,
    pub difficulty: Option<QuestionDifficulty>,
    pub created_by: Option<EntityId>,
    pub tags: Option<Vec<String>>,
}

/// Deadline Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineListParams {
    pub pagination: Pagination,
    pub filters: DeadlineFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeadlineFilters {
    pub deadline_type: Option<DeadlineType>,
    pub course_id: Option<EntityId>,
    pub is_active: Option<bool>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Deadline Extension Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionListParams {
    pub pagination: Pagination,
    pub filters: ExtensionFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionFilters {
    pub status: Option<DeadlineExtensionStatus>,
    pub course_id: Option<EntityId>,
    pub deadline_id: Option<EntityId>,
}

/// Attendance Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceListParams {
    pub pagination: Pagination,
    pub filters: AttendanceFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceFilters {
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub status: Option<AttendanceStatus>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

/// Attendance Date Range Params
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AttendanceDateRangeParams {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

/// Notification Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationListParams {
    pub pagination: Pagination,
    pub filters: NotificationFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationFilters {
    pub user_id: Option<EntityId>,
    pub notification_type: Option<NotificationType>,
    pub is_read: Option<bool>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Fee Structure Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeStructureListParams {
    pub pagination: Pagination,
    pub filters: FeeStructureFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeeStructureFilters {
    pub program_id: Option<EntityId>,
    pub academic_year_id: Option<EntityId>,
    pub fee_type: Option<FeeType>,
    pub is_mandatory: Option<bool>,
}

/// Student Account Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountListParams {
    pub pagination: Pagination,
    pub filters: AccountFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountFilters {
    pub status: Option<AccountStatus>,
    pub program_id: Option<EntityId>,
}

/// Invoice Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceListParams {
    pub pagination: Pagination,
    pub filters: InvoiceFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InvoiceFilters {
    pub student_id: Option<EntityId>,
    pub status: Option<PaymentStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Payment Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentListParams {
    pub pagination: Pagination,
    pub filters: PaymentFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaymentFilters {
    pub student_id: Option<EntityId>,
    pub invoice_id: Option<EntityId>,
    pub status: Option<PaymentStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Receipt Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReceiptListParams {
    pub pagination: Pagination,
    pub filters: ReceiptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReceiptFilters {
    pub student_id: Option<EntityId>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

/// Audit Log Repository Port
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogListParams {
    pub pagination: Pagination,
    pub filters: AuditLogFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogFilters {
    pub user_id: Option<EntityId>,
    pub entity_type: Option<String>,
    pub entity_id: Option<EntityId>,
    pub action: Option<String>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Faculty Repository Port
#[async_trait]
pub trait FacultyRepository: Send + Sync {
    async fn create(&self, faculty: &Faculty) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Faculty>>;
    async fn update(&self, faculty: &Faculty) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: FacultyListParams) -> DomainResult<PaginatedResult<Faculty>>;
    async fn get_with_departments(&self, id: EntityId) -> DomainResult<Option<FacultyWithDepartments>>;
}

/// Department Repository Port
#[async_trait]
pub trait DepartmentRepository: Send + Sync {
    async fn create(&self, department: &Department) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Department>>;
    async fn update(&self, department: &Department) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: DepartmentListParams) -> DomainResult<PaginatedResult<Department>>;
    async fn get_by_faculty(&self, faculty_id: EntityId) -> DomainResult<Vec<Department>>;
    async fn get_with_head(&self, id: EntityId) -> DomainResult<Option<DepartmentWithHead>>;
}

/// Program Repository Port
#[async_trait]
pub trait ProgramRepository: Send + Sync {
    async fn create(&self, program: &Program) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Program>>;
    async fn update(&self, program: &Program) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: ProgramListParams) -> DomainResult<PaginatedResult<Program>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Program>>;
    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<ProgramWithDetails>>;
}

/// Academic Year Repository Port
#[async_trait]
pub trait AcademicYearRepository: Send + Sync {
    async fn create(&self, year: &AcademicYear) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AcademicYear>>;
    async fn get_current(&self) -> DomainResult<Option<AcademicYear>>;
    async fn update(&self, year: &AcademicYear) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self) -> DomainResult<Vec<AcademicYear>>;
}

/// Semester Repository Port
#[async_trait]
pub trait SemesterRepository: Send + Sync {
    async fn create(&self, semester: &Semester) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Semester>>;
    async fn get_current(&self, academic_year_id: EntityId) -> DomainResult<Option<Semester>>;
    async fn update(&self, semester: &Semester) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_year(&self, academic_year_id: EntityId) -> DomainResult<Vec<Semester>>;
}

/// Course Repository Port
#[async_trait]
pub trait CourseRepository: Send + Sync {
    async fn create(&self, course: &Course) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Course>>;
    async fn get_by_code(&self, code: &CourseCode) -> DomainResult<Option<Course>>;
    async fn update(&self, course: &Course) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: CourseListParams) -> DomainResult<PaginatedResult<Course>>;
    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<CourseDetails>>;
    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Course>>;
    async fn get_published(&self) -> DomainResult<Vec<Course>>;
}

/// Course Prerequisite Repository Port
#[async_trait]
pub trait CoursePrerequisiteRepository: Send + Sync {
    async fn create(&self, prereq: &CoursePrerequisite) -> DomainResult<()>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<CoursePrerequisite>>;
    async fn delete(&self, course_id: EntityId, prerequisite_id: EntityId) -> DomainResult<()>;
    async fn check_prerequisites_met(&self, student_id: EntityId, course_id: EntityId) -> DomainResult<bool>;
}

/// Course Enrollment Repository Port
#[async_trait]
pub trait CourseEnrollmentRepository: Send + Sync {
    async fn create(&self, enrollment: &CourseEnrollment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseEnrollment>>;
    async fn get_by_student_and_course(&self, student_id: EntityId, course_id: EntityId, semester_id: EntityId) -> DomainResult<Option<CourseEnrollment>>;
    async fn update(&self, enrollment: &CourseEnrollment) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: EnrollmentListParams) -> DomainResult<PaginatedResult<CourseEnrollment>>;
    async fn get_student_enrollments(&self, student_id: EntityId, semester_id: Option<EntityId>) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_course_enrollments(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_enrollment_count(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<u32>;
}

/// Lecturer Course Assignment Repository Port
#[async_trait]
pub trait LecturerCourseAssignmentRepository: Send + Sync {
    async fn create(&self, assignment: &LecturerCourseAssignment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<LecturerCourseAssignment>>;
    async fn update(&self, assignment: &LecturerCourseAssignment) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: AssignmentListParams) -> DomainResult<PaginatedResult<LecturerCourseAssignment>>;
    async fn get_by_lecturer(&self, lecturer_id: EntityId, semester_id: EntityId) -> DomainResult<Vec<LecturerCourseAssignment>>;
    async fn get_by_course(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<Vec<LecturerCourseAssignment>>;
    async fn get_primary_lecturer(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<Option<LecturerCourseAssignment>>;
}

/// Course Module Repository Port
#[async_trait]
pub trait CourseModuleRepository: Send + Sync {
    async fn create(&self, module: &CourseModule) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseModule>>;
    async fn update(&self, module: &CourseModule) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_course(&self, course_id: EntityId) -> DomainResult<Vec<CourseModule>>;
    async fn reorder(&self, course_id: EntityId, module_ids: Vec<EntityId>) -> DomainResult<()>;
}

/// Lesson Repository Port
#[async_trait]
pub trait LessonRepository: Send + Sync {
    async fn create(&self, lesson: &Lesson) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Lesson>>;
    async fn get_with_content(&self, id: EntityId) -> DomainResult<Option<LessonWithContent>>;
    async fn update(&self, lesson: &Lesson) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_module(&self, module_id: EntityId) -> DomainResult<Vec<Lesson>>;
    async fn reorder(&self, module_id: EntityId, lesson_ids: Vec<EntityId>) -> DomainResult<()>;
}

/// Learning Material Repository Port
#[async_trait]
pub trait LearningMaterialRepository: Send + Sync {
    async fn create(&self, material: &LearningMaterial) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<LearningMaterial>>;
    async fn update(&self, material: &LearningMaterial) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_lesson(&self, lesson_id: EntityId) -> DomainResult<Vec<LearningMaterial>>;
    async fn list_by_course(&self, course_id: EntityId) -> DomainResult<Vec<LearningMaterial>>;
}

/// Lesson Progress Repository Port
#[async_trait]
pub trait LessonProgressRepository: Send + Sync {
    async fn create(&self, progress: &LessonProgress) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<LessonProgress>>;
    async fn get_by_student_and_lesson(&self, student_id: EntityId, lesson_id: EntityId) -> DomainResult<Option<LessonProgress>>;
    async fn update(&self, progress: &LessonProgress) -> DomainResult<()>;
    async fn list_by_student(&self, student_id: EntityId, course_id: Option<EntityId>) -> DomainResult<Vec<LessonProgress>>;
}

/// Course Announcement Repository Port
#[async_trait]
pub trait CourseAnnouncementRepository: Send + Sync {
    async fn create(&self, announcement: &CourseAnnouncement) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseAnnouncement>>;
    async fn update(&self, announcement: &CourseAnnouncement) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_course(&self, course_id: EntityId) -> DomainResult<Vec<CourseAnnouncement>>;
}

/// Assignment Repository Port
#[async_trait]
pub trait AssignmentRepository: Send + Sync {
    async fn create(&self, assignment: &Assignment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Assignment>>;
    async fn update(&self, assignment: &Assignment) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: AssignmentListParams) -> DomainResult<PaginatedResult<Assignment>>;
    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<AssignmentDetails>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Assignment>>;
    async fn get_published_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Assignment>>;
}

/// Assignment Attachment Repository Port
#[async_trait]
pub trait AssignmentAttachmentRepository: Send + Sync {
    async fn create(&self, attachment: &AssignmentAttachment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AssignmentAttachment>>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_assignment(&self, assignment_id: EntityId) -> DomainResult<Vec<AssignmentAttachment>>;
}

/// Assignment Submission Repository Port
#[async_trait]
pub trait AssignmentSubmissionRepository: Send + Sync {
    async fn create(&self, submission: &AssignmentSubmission) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AssignmentSubmission>>;
    async fn get_by_student_and_assignment(&self, student_id: EntityId, assignment_id: EntityId) -> DomainResult<Option<AssignmentSubmission>>;
    async fn update(&self, submission: &AssignmentSubmission) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: SubmissionListParams) -> DomainResult<PaginatedResult<AssignmentSubmission>>;
    async fn get_student_submissions(&self, student_id: EntityId, assignment_id: EntityId) -> DomainResult<Vec<AssignmentSubmission>>;
    async fn get_assignment_submissions(&self, assignment_id: EntityId) -> DomainResult<Vec<AssignmentSubmission>>;
    async fn get_latest_submission(&self, student_id: EntityId, assignment_id: EntityId) -> DomainResult<Option<AssignmentSubmission>>;
}

/// Submission File Repository Port
#[async_trait]
pub trait SubmissionFileRepository: Send + Sync {
    async fn create(&self, file: &SubmissionFile) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<SubmissionFile>>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_submission(&self, submission_id: EntityId) -> DomainResult<Vec<SubmissionFile>>;
}

/// Examination Repository Port
#[async_trait]
pub trait ExaminationRepository: Send + Sync {
    async fn create(&self, exam: &Examination) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Examination>>;
    async fn update(&self, exam: &Examination) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: ExaminationListParams) -> DomainResult<PaginatedResult<Examination>>;
    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<ExaminationDetails>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>>;
    async fn get_active_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>>;
    async fn get_available_for_student(&self, student_id: EntityId, course_id: EntityId) -> DomainResult<Vec<Examination>>;
}

/// Examination Question Repository Port
#[async_trait]
pub trait ExaminationQuestionRepository: Send + Sync {
    async fn create(&self, question: &ExaminationQuestion) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<ExaminationQuestion>>;
    async fn update(&self, question: &ExaminationQuestion) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_examination(&self, examination_id: EntityId) -> DomainResult<Vec<ExaminationQuestion>>;
    async fn reorder(&self, examination_id: EntityId, question_ids: Vec<EntityId>) -> DomainResult<()>;
}

/// Examination Attempt Repository Port
#[async_trait]
pub trait ExaminationAttemptRepository: Send + Sync {
    async fn create(&self, attempt: &ExaminationAttempt) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<ExaminationAttempt>>;
    async fn update(&self, attempt: &ExaminationAttempt) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: AttemptListParams) -> DomainResult<PaginatedResult<ExaminationAttempt>>;
    async fn get_by_student_and_examination(&self, student_id: EntityId, examination_id: EntityId) -> DomainResult<Option<ExaminationAttempt>>;
    async fn get_student_attempts(&self, student_id: EntityId, examination_id: EntityId) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_examination_attempts(&self, examination_id: EntityId) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_in_progress_attempts(&self, examination_id: EntityId) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_expired_attempts(&self) -> DomainResult<Vec<ExaminationAttempt>>;
}

/// Student Answer Repository Port
#[async_trait]
pub trait StudentAnswerRepository: Send + Sync {
    async fn create(&self, answer: &StudentAnswer) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAnswer>>;
    async fn get_by_attempt_and_question(&self, attempt_id: EntityId, question_id: EntityId) -> DomainResult<Option<StudentAnswer>>;
    async fn update(&self, answer: &StudentAnswer) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_attempt(&self, attempt_id: EntityId) -> DomainResult<Vec<StudentAnswer>>;
    async fn upsert(&self, answer: &StudentAnswer) -> DomainResult<()>;
}

/// Quiz Repository Port
#[async_trait]
pub trait QuizRepository: Send + Sync {
    async fn create(&self, quiz: &Quiz) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Quiz>>;
    async fn update(&self, quiz: &Quiz) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: QuizListParams) -> DomainResult<PaginatedResult<Quiz>>;
    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<QuizDetails>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Quiz>>;
    async fn get_published_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Quiz>>;
}

/// Quiz Question Repository Port
#[async_trait]
pub trait QuizQuestionRepository: Send + Sync {
    async fn create(&self, question: &QuizQuestion) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<QuizQuestion>>;
    async fn update(&self, question: &QuizQuestion) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_quiz(&self, quiz_id: EntityId) -> DomainResult<Vec<QuizQuestion>>;
    async fn reorder(&self, quiz_id: EntityId, question_ids: Vec<EntityId>) -> DomainResult<()>;
}

/// Quiz Attempt Repository Port
#[async_trait]
pub trait QuizAttemptRepository: Send + Sync {
    async fn create(&self, attempt: &QuizAttempt) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<QuizAttempt>>;
    async fn update(&self, attempt: &QuizAttempt) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: QuizAttemptListParams) -> DomainResult<PaginatedResult<QuizAttempt>>;
    async fn get_by_student_and_quiz(&self, student_id: EntityId, quiz_id: EntityId) -> DomainResult<Vec<QuizAttempt>>;
}

/// Quiz Answer Repository Port
#[async_trait]
pub trait QuizAnswerRepository: Send + Sync {
    async fn create(&self, answer: &QuizAnswer) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<QuizAnswer>>;
    async fn get_by_attempt_and_question(&self, attempt_id: EntityId, question_id: EntityId) -> DomainResult<Option<QuizAnswer>>;
    async fn update(&self, answer: &QuizAnswer) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_attempt(&self, attempt_id: EntityId) -> DomainResult<Vec<QuizAnswer>>;
    async fn upsert(&self, answer: &QuizAnswer) -> DomainResult<()>;
}

/// Question Bank Repository Port
#[async_trait]
pub trait QuestionBankRepository: Send + Sync {
    async fn create(&self, question: &BankQuestion) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<BankQuestion>>;
    async fn update(&self, question: &BankQuestion) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: QuestionBankListParams) -> DomainResult<PaginatedResult<BankQuestion>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<BankQuestion>>;
    async fn get_by_tags(&self, tags: Vec<String>) -> DomainResult<Vec<BankQuestion>>;
}

/// Deadline Repository Port
#[async_trait]
pub trait DeadlineRepository: Send + Sync {
    async fn create(&self, deadline: &Deadline) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Deadline>>;
    async fn update(&self, deadline: &Deadline) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: DeadlineListParams) -> DomainResult<PaginatedResult<Deadline>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Deadline>>;
    async fn get_upcoming(&self, student_id: EntityId, days: u32) -> DomainResult<Vec<Deadline>>;
    async fn get_overdue(&self) -> DomainResult<Vec<Deadline>>;
}

/// Deadline Extension Repository Port
#[async_trait]
pub trait DeadlineExtensionRepository: Send + Sync {
    async fn create(&self, extension: &DeadlineExtension) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<DeadlineExtension>>;
    async fn update(&self, extension: &DeadlineExtension) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: ExtensionListParams) -> DomainResult<PaginatedResult<DeadlineExtension>>;
    async fn get_by_deadline(&self, deadline_id: EntityId) -> DomainResult<Vec<DeadlineExtension>>;
    async fn get_pending(&self, course_id: Option<EntityId>) -> DomainResult<Vec<DeadlineExtension>>;
}

/// Attendance Repository Port
#[async_trait]
pub trait AttendanceRepository: Send + Sync {
    async fn create(&self, record: &AttendanceRecord) -> DomainResult<()>;
    async fn bulk_create(&self, records: Vec<AttendanceRecord>) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AttendanceRecord>>;
    async fn update(&self, record: &AttendanceRecord) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: AttendanceListParams) -> DomainResult<PaginatedResult<AttendanceRecord>>;
    async fn get_student_attendance(&self, student_id: EntityId, course_id: EntityId, params: AttendanceDateRangeParams) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_course_attendance(&self, course_id: EntityId, date: NaiveDate) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_student_summary(&self, student_id: EntityId, course_id: EntityId, params: AttendanceDateRangeParams) -> DomainResult<AttendanceSummary>;
    async fn get_course_summary(&self, course_id: EntityId, params: AttendanceDateRangeParams) -> DomainResult<CourseAttendanceSummary>;
    async fn check_exists(&self, student_id: EntityId, course_id: EntityId, date: NaiveDate) -> DomainResult<bool>;
}

/// Notification Repository Port
#[async_trait]
pub trait NotificationRepository: Send + Sync {
    async fn create(&self, notification: &Notification) -> DomainResult<()>;
    async fn bulk_create(&self, notifications: Vec<Notification>) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Notification>>;
    async fn update(&self, notification: &Notification) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: NotificationListParams) -> DomainResult<PaginatedResult<Notification>>;
    async fn get_unread_count(&self, user_id: EntityId) -> DomainResult<u32>;
    async fn mark_as_read(&self, id: EntityId) -> DomainResult<()>;
    async fn mark_all_as_read(&self, user_id: EntityId) -> DomainResult<u32>;
}

/// Fee Structure Repository Port
#[async_trait]
pub trait FeeStructureRepository: Send + Sync {
    async fn create(&self, fee: &FeeStructure) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FeeStructure>>;
    async fn update(&self, fee: &FeeStructure) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: FeeStructureListParams) -> DomainResult<PaginatedResult<FeeStructure>>;
    async fn get_by_program_and_year(&self, program_id: EntityId, academic_year_id: EntityId) -> DomainResult<Vec<FeeStructure>>;
}

/// Student Account Repository Port
#[async_trait]
pub trait StudentAccountRepository: Send + Sync {
    async fn create(&self, account: &StudentAccount) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn get_by_student_id(&self, student_id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn update(&self, account: &StudentAccount) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: AccountListParams) -> DomainResult<PaginatedResult<StudentAccount>>;
}

/// Invoice Repository Port
#[async_trait]
pub trait InvoiceRepository: Send + Sync {
    async fn create(&self, invoice: &Invoice) -> DomainResult<()>;
    async fn bulk_create(&self, invoices: Vec<Invoice>) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Invoice>>;
    async fn update(&self, invoice: &Invoice) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: InvoiceListParams) -> DomainResult<PaginatedResult<Invoice>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Invoice>>;
    async fn get_outstanding(&self, student_id: EntityId) -> DomainResult<Vec<Invoice>>;
    async fn get_overdue(&self) -> DomainResult<Vec<Invoice>>;
}

/// Payment Repository Port
#[async_trait]
pub trait PaymentRepository: Send + Sync {
    async fn create(&self, payment: &Payment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Payment>>;
    async fn update(&self, payment: &Payment) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: PaymentListParams) -> DomainResult<PaginatedResult<Payment>>;
    async fn get_by_invoice(&self, invoice_id: EntityId) -> DomainResult<Vec<Payment>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Payment>>;
    async fn get_by_status(&self, status: PaymentStatus) -> DomainResult<Vec<Payment>>;
}

/// Receipt Repository Port
#[async_trait]
pub trait ReceiptRepository: Send + Sync {
    async fn create(&self, receipt: &Receipt) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Receipt>>;
    async fn get_by_payment(&self, payment_id: EntityId) -> DomainResult<Option<Receipt>>;
    async fn list(&self, params: ReceiptListParams) -> DomainResult<PaginatedResult<Receipt>>;
}

/// Audit Log Repository Port
#[async_trait]
pub trait AuditLogRepository: Send + Sync {
    async fn create(&self, log: &AuditLog) -> DomainResult<()>;
    async fn list(&self, params: AuditLogListParams) -> DomainResult<PaginatedResult<AuditLog>>;
    async fn get_by_entity(&self, entity_type: &str, entity_id: EntityId) -> DomainResult<Vec<AuditLog>>;
    async fn get_by_user(&self, user_id: EntityId) -> DomainResult<Vec<AuditLog>>;
}

/// External Service Ports

/// Email Service Port
#[async_trait]
pub trait EmailService: Send + Sync {
    async fn send(&self, to: &[String], subject: &str, body: &str, is_html: bool) -> DomainResult<()>;
    async fn send_with_attachments(&self, to: &[String], subject: &str, body: &str, is_html: bool, attachments: Vec<EmailAttachment>) -> DomainResult<()>;
    async fn send_template(&self, template: &str, to: &[String], variables: HashMap<String, String>) -> DomainResult<()>;
}

/// SMS Service Port
#[async_trait]
pub trait SmsService: Send + Sync {
    async fn send(&self, to: &str, message: &str) -> DomainResult<()>;
    async fn send_bulk(&self, recipients: &[(String, String)], message: &str) -> DomainResult<()>;
}

/// File Storage Port
#[async_trait]
pub trait FileStorage: Send + Sync {
    async fn upload(&self, path: &str, content: &[u8], content_type: &str) -> DomainResult<String>;
    async fn download(&self, path: &str) -> DomainResult<Vec<u8>>;
    async fn delete(&self, path: &str) -> DomainResult<()>;
    async fn get_download_url(&self, path: &str, expires_in: u64) -> DomainResult<String>;
    async fn get_upload_url(&self, path: &str, content_type: &str, expires_in: u64) -> DomainResult<String>;
    async fn exists(&self, path: &str) -> DomainResult<bool>;
    async fn copy(&self, from: &str, to: &str) -> DomainResult<()>;
    async fn move_file(&self, from: &str, to: &str) -> DomainResult<()>;
    async fn list(&self, prefix: &str) -> DomainResult<Vec<String>>;
}

/// Cache Port
#[async_trait]
pub trait Cache: Send + Sync {
    async fn get(&self, key: &str) -> DomainResult<Option<String>>;
    async fn set(&self, key: &str, value: &str, ttl: Option<u64>) -> DomainResult<()>;
    async fn delete(&self, key: &str) -> DomainResult<()>;
    async fn exists(&self, key: &str) -> DomainResult<bool>;
    async fn increment(&self, key: &str, delta: i64) -> DomainResult<i64>;
    async fn get_set(&self, key: &str, value: &str, ttl: Option<u64>) -> DomainResult<Option<String>>;
}

/// Message Queue Port
#[async_trait]
pub trait MessageQueue: Send + Sync {
    async fn publish(&self, subject: &str, payload: &[u8]) -> DomainResult<()>;
    async fn subscribe(&self, subject: &str, handler: Box<dyn Fn(&[u8]) -> DomainResult<()> + Send + Sync>) -> DomainResult<()>;
    async fn request(&self, subject: &str, payload: &[u8], timeout: std::time::Duration) -> DomainResult<Vec<u8>>;
}

/// Event Publisher Port
#[async_trait]
pub trait EventPublisher: Send + Sync {
    async fn publish(&self, event: domain::events::DomainEvent) -> DomainResult<()>;
    async fn publish_batch(&self, events: Vec<domain::events::DomainEvent>) -> DomainResult<()>;
}

/// Password Hashing Port
#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: &str) -> DomainResult<String>;
    async fn verify(&self, password: &str, hash: &str) -> DomainResult<bool>;
}

/// Token Store Port
#[async_trait]
pub trait TokenStore: Send + Sync {
    async fn store_refresh_token(&self, user_id: EntityId, token: String, expires_at: DateTime<Utc>) -> DomainResult<()>;
    async fn validate_refresh_token(&self, token: &str) -> DomainResult<EntityId>;
    async fn revoke_refresh_token(&self, token: &str) -> DomainResult<()>;
    async fn revoke_all_user_tokens(&self, user_id: EntityId) -> DomainResult<()>;
}

/// Password Reset Store Port
#[async_trait]
pub trait PasswordResetStore: Send + Sync {
    async fn store_token(&self, user_id: EntityId, token: String, expires_at: DateTime<Utc>) -> DomainResult<()>;
    async fn validate_token(&self, token: &str) -> DomainResult<EntityId>;
    async fn consume_token(&self, token: &str) -> DomainResult<()>;
}

/// Email Verification Store Port
#[async_trait]
pub trait EmailVerificationStore: Send + Sync {
    async fn store_token(&self, user_id: EntityId, token: String, expires_at: DateTime<Utc>) -> DomainResult<()>;
    async fn validate_token(&self, token: &str) -> DomainResult<EntityId>;
    async fn consume_token(&self, token: &str) -> DomainResult<()>;
}

/// Rate Limiter Port
#[async_trait]
pub trait RateLimiter: Send + Sync {
    async fn check_rate_limit(&self, key: &str, limit: u32, window_seconds: u64) -> DomainResult<bool>;
    async fn increment(&self, key: &str, window_seconds: u64) -> DomainResult<u32>;
    async fn reset(&self, key: &str) -> DomainResult<()>;
}

/// Search Port
#[async_trait]
pub trait SearchService: Send + Sync {
    async fn index_document(&self, index: &str, id: &str, document: serde_json::Value) -> DomainResult<()>;
    async fn delete_document(&self, index: &str, id: &str) -> DomainResult<()>;
    async fn search(&self, index: &str, query: &str, filters: HashMap<String, String>, pagination: Pagination) -> DomainResult<SearchResults>;
    async fn suggest(&self, index: &str, prefix: &str) -> DomainResult<Vec<String>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub total: u64,
    pub items: Vec<SearchHit>,
    pub page: u32,
    pub per_page: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub score: f32,
    pub document: serde_json::Value,
}



/// Paginated result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: Pagination) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: pagination.page,
            per_page: pagination.per_page,
            total_pages,
        }
    }
}

/// Composite types for repositories
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacultyWithDepartments {
    pub faculty: Faculty,
    pub departments: Vec<Department>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepartmentWithHead {
    pub department: Department,
    pub head: Option<Lecturer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramWithDetails {
    pub program: Program,
    pub department: Department,
    pub courses: Vec<Course>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseDetails {
    pub course: Course,
    pub modules: Vec<CourseModule>,
    pub prerequisites: Vec<CoursePrerequisite>,
    pub lecturers: Vec<LecturerCourseAssignment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonWithContent {
    pub lesson: Lesson,
    pub materials: Vec<LearningMaterial>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentDetails {
    pub assignment: Assignment,
    pub attachments: Vec<AssignmentAttachment>,
    pub submission_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationDetails {
    pub examination: Examination,
    pub questions: Vec<ExaminationQuestion>,
    pub attempt_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizDetails {
    pub quiz: Quiz,
    pub questions: Vec<QuizQuestion>,
    pub attempt_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceSummary {
    pub student_id: EntityId,
    pub total_sessions: u32,
    pub attended: u32,
    pub absent: u32,
    pub late: u32,
    pub excused: u32,
    pub percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseAttendanceSummary {
    pub course_id: EntityId,
    pub total_students: u32,
    pub average_percentage: f32,
    pub sessions_held: u32,
    pub below_threshold: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailAttachment {
    pub filename: String,
    pub content: Vec<u8>,
    pub mime_type: String,
}