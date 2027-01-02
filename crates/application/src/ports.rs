//! Application Ports - Repository interfaces and external service contracts

use crate::common::{
    AccountFilters, AccountListParams, AssignmentFilters, AssignmentListParams, AttemptFilters,
    AttemptListParams, AttendanceDateRangeParams, AttendanceFilters, AttendanceListParams,
    AttendanceSummary, CourseAttendanceSummary,
    AuditLogFilters, AuditLogListParams, ApplicationFilters, ApplicationListParams,
    BudgetFilters, BudgetListParams, CalendarParams, ChartOfAccountsFilters,
    ChartOfAccountsListParams, CourseFilters, CourseListParams,
    CourseDetails, LessonWithContent,
    CreateCourseRequirementCommand, CreateEligibilityRuleCommand,
    CreatePostCommand, CreateThreadCommand, DeadlineFilters, DeadlineListParams,
    DepartmentFilters, DepartmentListParams, DepartmentWithHead,
    EnrollmentFilters, EnrollmentListParams,
    ExaminationFilters, ExaminationListParams, ExaminationDetails,
    ExtensionFilters, ExtensionListParams,
    FacultyFilters, FacultyListParams, FacultyWithDepartments,
    FeeStructureFilters, FeeStructureListParams,
    FileFilters, FileListParams,
    FinancialCategoryFilters, FinancialCategoryListParams,
    FinancialItemFilters, FinancialItemListParams,
    GroupDiscussionListParams, GroupListParams, BlogListParams,
    IncomeSourceFilters, IncomeSourceListParams,
    InvoiceFilters, InvoiceListParams,
    JournalEntryFilters, JournalEntryListParams,
    LecturerFilters, LecturerListParams, LessonProgressStatus,
    NotificationFilters, NotificationListParams, PaginatedResult,
    PaymentFilters, PaymentListParams,
    PostFilters, PostListParams, PostSearchParams, PostSort,
    ProgramFilters, ProgramListParams, ProgramWithDetails,
    QuestionBankFilters, QuestionBankListParams,
    QuizAttemptFilters, QuizAttemptListParams,
    QuizFilters, QuizListParams, QuizDetails,
    ReceiptFilters, ReceiptListParams,
    ScholarshipFilters, ScholarshipListParams,
    SponsorFilters, SponsorListParams,
    PayrollRecordFilters, PayrollRecordListParams,
    SupplierFilters, SupplierListParams,
    PurchaseOrderFilters, PurchaseOrderListParams,
    StudentFilters, StudentListParams,
    StudentAccountFilters, StudentAccountListParams,
    CertificateListParams,
    SubmissionFilters, SubmissionListParams,
    ThreadFilters, ThreadListParams, ThreadSearchParams, ThreadSort,
    UpdateCourseRequirementCommand, UpdateEligibilityRuleCommand,
    UpdatePostCommand, UpdateThreadCommand,
    UserFilters, UserListParams,
    CourseRequirementListParams, EligibilityRuleListParams,
    AssignmentDetails,
    Worker, WorkerTask, WorkerScheduleItem, WorkerListParams, WorkerFilters, WorkerScheduleParams,
};
use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use domain::{
    errors::{DomainError, DomainResult},
    AcademicEvent, AcademicTitle, AcademicYear, AcademicYearStatus, AccountStatus, Assignment,
    AssignmentAttachment, AssignmentQuestion, AssignmentQuestionType, AssignmentStatus, AssignmentSubmission, AttendanceRecord,
    AttendanceStatus, AuditLog, BankQuestion, CalendarEventType, Course, CourseAnnouncement,
    CourseCode, CourseEnrollment, CourseLevel, CourseModule, CoursePrerequisite, CourseStatus,
    CourseType, CreditHours, Deadline, DeadlineExtension, DeadlineExtensionStatus, DeadlineType,
    Department, DiscussionPost, DiscussionReaction, DiscussionStatus, DiscussionThread, Email,
    EmployeeNumber, EmploymentStatus as DomainEmploymentStatus, EnrollmentStatus, EntityId,
    Examination, ExaminationAttempt, ExaminationQuestion, ExaminationStatus, Faculty,
    FacultyStatus, FeeStructure, FeeType, Grade, GradeLetter, Group, GroupDiscussion,
    GroupDiscussionPost, GroupMember, DiscussionSettings, Certificate,
    CertificateTemplate, BlogPost, Invoice, LearningMaterial, Lecturer,
    LecturerCourseAssignment, Lesson, LessonProgress, LatePenalty, MaterialType, Money,
    Notification, NotificationType, Pagination, PasswordHash, Payment, PaymentMethod,
    PaymentStatus, Percentage, PhoneNumber, Program, ProgramType, Question, QuestionBank,
    QuestionBankQuestion, QuestionDifficulty, QuestionType, Quiz, QuizAnswer,
    QuizAttempt, QuizQuestion, QuizStatus, ReactionType, Receipt, RegistrationNumber,
    FinancialCategory, FinancialItem, IncomeSource, ChartOfAccounts,
    JournalEntry, Budget, BudgetAllocation, Scholarship, Sponsor,
    SponsorshipAllocation, PayrollRecord, Supplier, PurchaseOrder,
    ResultApprovalStatus, Semester, SemesterType, Sort, Student,
    StudentAccount, StudentAnswer, SubmissionFile, SubmissionStatus,
    User, UserRole, UserStatus,
    ApplicationStatus, EnrollmentType,
    CourseApplication, ApplicationDocument, EligibilityRule, CourseRequirement,
};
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

/// Student Repository Port
#[async_trait]
pub trait StudentRepository: Send + Sync {
    async fn create(&self, student: &Student) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Student>>;
    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Student>>;
    async fn get_by_registration(
        &self,
        reg_number: &RegistrationNumber,
    ) -> DomainResult<Option<Student>>;
    async fn update(&self, student: &Student) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: StudentListParams) -> DomainResult<PaginatedResult<Student>>;
    async fn get_by_program(&self, program_id: EntityId) -> DomainResult<Vec<Student>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Student>>;
    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Student>>;
}

/// Enrollment Repository Port
#[async_trait]
pub trait EnrollmentRepository: Send + Sync {
    async fn create(&self, enrollment: &CourseEnrollment) -> DomainResult<CourseEnrollment>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseEnrollment>>;
    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn update_status(
        &self,
        enrollment_id: EntityId,
        status: EnrollmentStatus,
    ) -> DomainResult<CourseEnrollment>;
    async fn count_student_enrollments(&self, student_id: EntityId) -> DomainResult<u32>;
    async fn count_course_enrollments(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<u32>;
    async fn check_enrollment_exists(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<bool>;
}

/// Grade Repository Port
#[async_trait]
pub trait GradeRepository: Send + Sync {
    async fn create(&self, grade: &Grade) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Grade>>;
    async fn get_student_grades(
        &self,
        student_id: EntityId,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<Grade>>;
    async fn update(&self, grade: &Grade) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn get_student_grades_for_course(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<Vec<Grade>>;
}

/// Course Requirement Repository Port
#[async_trait]
pub trait CourseRequirementRepository: Send + Sync {
    async fn create(&self, requirement: &CourseRequirement) -> DomainResult<CourseRequirement>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseRequirement>>;
    async fn get_course_requirements(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirement>>;
    async fn update(&self, requirement: &CourseRequirement) -> DomainResult<CourseRequirement>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: CourseRequirementListParams) -> DomainResult<PaginatedResult<CourseRequirement>>;
}

/// Eligibility Rule Repository Port
#[async_trait]
pub trait EligibilityRuleRepository: Send + Sync {
    async fn create(&self, rule: &EligibilityRule) -> DomainResult<EligibilityRule>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<EligibilityRule>>;
    async fn get_course_rules(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRule>>;
    async fn update(&self, rule: &EligibilityRule) -> DomainResult<EligibilityRule>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: EligibilityRuleListParams) -> DomainResult<PaginatedResult<EligibilityRule>>;
}

/// Fee Structure Repository Port
#[async_trait]
pub trait FeeStructureRepository: Send + Sync {
    async fn create(&self, fee_structure: &FeeStructure) -> DomainResult<FeeStructure>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FeeStructure>>;
    async fn update(&self, fee_structure: &FeeStructure) -> DomainResult<FeeStructure>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: FeeStructureListParams) -> DomainResult<PaginatedResult<FeeStructure>>;
    async fn get_by_program_and_year(
        &self,
        program_id: EntityId,
        academic_year_id: EntityId,
    ) -> DomainResult<Vec<FeeStructure>>;
}

/// Invoice Repository Port
#[async_trait]
pub trait InvoiceRepository: Send + Sync {
    async fn create(&self, invoice: &Invoice) -> DomainResult<Invoice>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Invoice>>;
    async fn get_student_invoices(
        &self,
        student_account_id: EntityId,
    ) -> DomainResult<Vec<Invoice>>;
    async fn update(&self, invoice: &Invoice) -> DomainResult<Invoice>;
    async fn list(&self, params: InvoiceListParams) -> DomainResult<PaginatedResult<Invoice>>;
}

/// Payment Repository Port
#[async_trait]
pub trait PaymentRepository: Send + Sync {
    async fn create(&self, payment: &Payment) -> DomainResult<Payment>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Payment>>;
    async fn get_invoice_payments(
        &self,
        invoice_id: EntityId,
    ) -> DomainResult<Vec<Payment>>;
    async fn update(&self, payment: &Payment) -> DomainResult<Payment>;
    async fn list(&self, params: PaymentListParams) -> DomainResult<PaginatedResult<Payment>>;
}

/// Receipt Repository Port
#[async_trait]
pub trait ReceiptRepository: Send + Sync {
    async fn create(&self, receipt: &Receipt) -> DomainResult<Receipt>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Receipt>>;
    async fn get_payment_receipt(
        &self,
        payment_id: EntityId,
    ) -> DomainResult<Option<Receipt>>;
    async fn update(&self, receipt: &Receipt) -> DomainResult<Receipt>;
    async fn list(&self, params: ReceiptListParams) -> DomainResult<PaginatedResult<Receipt>>;
}

/// Student Account Repository Port
#[async_trait]
pub trait StudentAccountRepository: Send + Sync {
    async fn create(&self, account: &StudentAccount) -> DomainResult<StudentAccount>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn get_by_student_id(&self, student_id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn update(&self, account: &StudentAccount) -> DomainResult<StudentAccount>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: StudentAccountListParams) -> DomainResult<PaginatedResult<StudentAccount>>;
}

/// Worker Repository Port
#[async_trait]
pub trait WorkerRepository: Send + Sync {
    async fn create(&self, worker: &Worker) -> DomainResult<Worker>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Worker>>;
    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Worker>>;
    async fn get_by_employee_number(&self, emp_number: &str) -> DomainResult<Option<Worker>>;
    async fn update(&self, worker: &Worker) -> DomainResult<Worker>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: WorkerListParams) -> DomainResult<PaginatedResult<Worker>>;
    async fn get_worker_tasks(&self, worker_id: EntityId, status: Option<String>) -> DomainResult<Vec<WorkerTask>>;
    async fn get_worker_schedule(&self, worker_id: EntityId, start_date: Option<String>, end_date: Option<String>) -> DomainResult<Vec<WorkerScheduleItem>>;
    async fn create_task(&self, task: &WorkerTask) -> DomainResult<WorkerTask>;
    async fn update_task(&self, task: &WorkerTask) -> DomainResult<WorkerTask>;
    async fn create_schedule_item(&self, item: &WorkerScheduleItem) -> DomainResult<WorkerScheduleItem>;
}

/// Lecturer Repository Port
#[async_trait]
pub trait LecturerRepository: Send + Sync {
    async fn create(&self, lecturer: &Lecturer) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Lecturer>>;
    async fn get_by_user_id(&self, user_id: EntityId) -> DomainResult<Option<Lecturer>>;
    async fn get_by_employee_number(
        &self,
        emp_number: &EmployeeNumber,
    ) -> DomainResult<Option<Lecturer>>;
    async fn update(&self, lecturer: &Lecturer) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: LecturerListParams) -> DomainResult<PaginatedResult<Lecturer>>;
    async fn get_by_department(&self, department_id: EntityId) -> DomainResult<Vec<Lecturer>>;
}

/// Faculty Repository Port
#[async_trait]
pub trait FacultyRepository: Send + Sync {
    async fn create(&self, faculty: &Faculty) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Faculty>>;
    async fn update(&self, faculty: &Faculty) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: FacultyListParams) -> DomainResult<PaginatedResult<Faculty>>;
    async fn get_with_departments(
        &self,
        id: EntityId,
    ) -> DomainResult<Option<FacultyWithDepartments>>;
}

/// Department Repository Port
#[async_trait]
pub trait DepartmentRepository: Send + Sync {
    async fn create(&self, department: &Department) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Department>>;
    async fn update(&self, department: &Department) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: DepartmentListParams)
        -> DomainResult<PaginatedResult<Department>>;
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
    async fn check_prerequisites_met(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<bool>;
}

/// Course Enrollment Repository Port
#[async_trait]
pub trait CourseEnrollmentRepository: Send + Sync {
    async fn create(&self, enrollment: &CourseEnrollment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseEnrollment>>;
    async fn get_by_student_and_course(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Option<CourseEnrollment>>;
    async fn update(&self, enrollment: &CourseEnrollment) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: EnrollmentListParams) -> DomainResult<PaginatedResult<CourseEnrollment>>;
    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_course_enrollments(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<CourseEnrollment>>;
    async fn get_enrollment_count(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<u32>;
}

/// Lecturer Course Assignment Repository Port
#[async_trait]
pub trait LecturerCourseAssignmentRepository: Send + Sync {
    async fn create(&self, assignment: &LecturerCourseAssignment) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<LecturerCourseAssignment>>;
    async fn update(&self, assignment: &LecturerCourseAssignment) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: AssignmentListParams,
    ) -> DomainResult<PaginatedResult<LecturerCourseAssignment>>;
    async fn get_by_lecturer(
        &self,
        lecturer_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<LecturerCourseAssignment>>;
    async fn get_by_course(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<LecturerCourseAssignment>>;
    async fn get_primary_lecturer(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Option<LecturerCourseAssignment>>;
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
    async fn get_by_student_and_lesson(
        &self,
        student_id: EntityId,
        lesson_id: EntityId,
    ) -> DomainResult<Option<LessonProgress>>;
    async fn update(&self, progress: &LessonProgress) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_student(
        &self,
        student_id: EntityId,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<LessonProgress>>;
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
    async fn list(&self, params: AssignmentListParams)
        -> DomainResult<PaginatedResult<Assignment>>;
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
    async fn list_by_assignment(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentAttachment>>;
}

/// Assignment Submission Repository Port
#[async_trait]
pub trait AssignmentSubmissionRepository: Send + Sync {
    async fn create(&self, submission: &AssignmentSubmission) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AssignmentSubmission>>;
    async fn get_by_student_and_assignment(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<Option<AssignmentSubmission>>;
    async fn update(&self, submission: &AssignmentSubmission) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: SubmissionListParams,
    ) -> DomainResult<PaginatedResult<AssignmentSubmission>>;
    async fn get_student_submissions(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentSubmission>>;
    async fn get_assignment_submissions(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentSubmission>>;
    async fn get_latest_submission(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<Option<AssignmentSubmission>>;
}

/// Assignment Question Repository Port
#[async_trait]
pub trait AssignmentQuestionRepository: Send + Sync {
    async fn create(&self, question: &AssignmentQuestion) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AssignmentQuestion>>;
    async fn update(&self, question: &AssignmentQuestion) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_assignment(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentQuestion>>;
}

/// Submission File Repository Port
#[async_trait]
pub trait SubmissionFileRepository: Send + Sync {
    async fn create(&self, file: &SubmissionFile) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<SubmissionFile>>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_submission(
        &self,
        submission_id: EntityId,
    ) -> DomainResult<Vec<SubmissionFile>>;
}

/// Examination Repository Port
#[async_trait]
pub trait ExaminationRepository: Send + Sync {
    async fn create(&self, exam: &Examination) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Examination>>;
    async fn update(&self, exam: &Examination) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: ExaminationListParams,
    ) -> DomainResult<PaginatedResult<Examination>>;
    async fn get_with_details(&self, id: EntityId) -> DomainResult<Option<ExaminationDetails>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>>;
    async fn get_active_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Examination>>;
    async fn get_available_for_student(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<Vec<Examination>>;
}

/// Examination Question Repository Port
#[async_trait]
pub trait ExaminationQuestionRepository: Send + Sync {
    async fn create(&self, question: &ExaminationQuestion) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<ExaminationQuestion>>;
    async fn update(&self, question: &ExaminationQuestion) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_examination(
        &self,
        examination_id: EntityId,
    ) -> DomainResult<Vec<ExaminationQuestion>>;
    async fn reorder(
        &self,
        examination_id: EntityId,
        question_ids: Vec<EntityId>,
    ) -> DomainResult<()>;
}

/// Examination Attempt Repository Port
#[async_trait]
pub trait ExaminationAttemptRepository: Send + Sync {
    async fn create(&self, attempt: &ExaminationAttempt) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<ExaminationAttempt>>;
    async fn update(&self, attempt: &ExaminationAttempt) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: AttemptListParams,
    ) -> DomainResult<PaginatedResult<ExaminationAttempt>>;
    async fn get_by_student_and_examination(
        &self,
        student_id: EntityId,
        examination_id: EntityId,
    ) -> DomainResult<Option<ExaminationAttempt>>;
    async fn get_student_attempts(
        &self,
        student_id: EntityId,
        examination_id: EntityId,
    ) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_examination_attempts(
        &self,
        examination_id: EntityId,
    ) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_in_progress_attempts(
        &self,
        examination_id: EntityId,
    ) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_expired_attempts(&self) -> DomainResult<Vec<ExaminationAttempt>>;
}

/// Student Answer Repository Port
#[async_trait]
pub trait StudentAnswerRepository: Send + Sync {
    async fn create(&self, answer: &StudentAnswer) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAnswer>>;
    async fn get_by_attempt_and_question(
        &self,
        attempt_id: EntityId,
        question_id: EntityId,
    ) -> DomainResult<Option<StudentAnswer>>;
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
    async fn list(&self, params: QuizListParams) -> DomainResult<PaginatedResult<Quiz>>;
    async fn get_by_quiz(&self, quiz_id: EntityId) -> DomainResult<Vec<QuizQuestion>>;
    async fn reorder(&self, quiz_id: EntityId, question_ids: Vec<EntityId>) -> DomainResult<()>;
}

/// Quiz Attempt Repository Port
#[async_trait]
pub trait QuizAttemptRepository: Send + Sync {
    async fn create(&self, attempt: &QuizAttempt) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<QuizAttempt>>;
    async fn update(&self, attempt: &QuizAttempt) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: QuizAttemptListParams,
    ) -> DomainResult<PaginatedResult<QuizAttempt>>;
    async fn get_by_student_and_quiz(
        &self,
        student_id: EntityId,
        quiz_id: EntityId,
    ) -> DomainResult<Vec<QuizAttempt>>;
}

/// Quiz Answer Repository Port
#[async_trait]
pub trait QuizAnswerRepository: Send + Sync {
    async fn create(&self, answer: &QuizAnswer) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<QuizAnswer>>;
    async fn get_by_attempt_and_question(
        &self,
        attempt_id: EntityId,
        question_id: EntityId,
    ) -> DomainResult<Option<QuizAnswer>>;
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
    async fn list(
        &self,
        params: QuestionBankListParams,
    ) -> DomainResult<PaginatedResult<BankQuestion>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<BankQuestion>>;
    async fn get_by_tags(&self, tags: Vec<String>) -> DomainResult<Vec<BankQuestion>>;
}

/// Question Bank Repository Port - collections of questions
#[async_trait]
pub trait QuestionLibraryRepository: Send + Sync {
    async fn create(&self, bank: &QuestionBank) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<QuestionBank>>;
    async fn update(&self, bank: &QuestionBank) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: QuestionBankListParams) -> DomainResult<PaginatedResult<QuestionBank>>;
    async fn get_by_instructor(&self, instructor_id: EntityId) -> DomainResult<Vec<QuestionBank>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<QuestionBank>>;
}

/// Question Bank Question Repository Port - links questions to banks
#[async_trait]
pub trait QuestionBankQuestionRepository: Send + Sync {
    async fn create(&self, link: &QuestionBankQuestion) -> DomainResult<()>;
    async fn delete(&self, bank_id: EntityId, question_id: EntityId) -> DomainResult<()>;
    async fn list_by_bank(&self, bank_id: EntityId) -> DomainResult<Vec<BankQuestion>>;
    async fn list_by_question(&self, question_id: EntityId) -> DomainResult<Vec<QuestionBank>>;
}

/// Question List Params
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionListParams {
    pub page: u32,
    pub per_page: u32,
    pub search: Option<String>,
    pub instructor_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub question_type: Option<domain::enums::QuestionType>,
    pub difficulty: Option<domain::enums::QuestionDifficulty>,
    pub is_public: Option<bool>,
}

/// Command types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateQuestionCommand {
    pub instructor_id: EntityId,
    pub course_id: Option<EntityId>,
    pub title: String,
    pub question_text: String,
    pub question_type: domain::enums::QuestionType,
    pub difficulty: domain::enums::QuestionDifficulty,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub explanation: Option<String>,
    pub points: u32,
    pub tags: Option<Vec<String>>,
    pub is_public: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateQuestionCommand {
    pub title: Option<String>,
    pub question_text: Option<String>,
    pub question_type: Option<domain::enums::QuestionType>,
    pub difficulty: Option<domain::enums::QuestionDifficulty>,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub explanation: Option<String>,
    pub points: Option<u32>,
    pub tags: Option<Vec<String>>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateQuestionBankCommand {
    pub instructor_id: EntityId,
    pub course_id: Option<EntityId>,
    pub name: String,
    pub description: Option<String>,
    pub is_public: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateQuestionBankCommand {
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddQuestionToBankCommand {
    pub question_id: EntityId,
    pub order_index: i32,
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
    async fn get_by_assignment(&self, assignment_id: EntityId) -> DomainResult<Option<Deadline>>;
    async fn get_by_examination(&self, examination_id: EntityId) -> DomainResult<Option<Deadline>>;
    async fn get_by_quiz(&self, quiz_id: EntityId) -> DomainResult<Option<Deadline>>;
    async fn get_active_with_unsent_reminders(&self) -> DomainResult<Vec<Deadline>>;
    async fn get_academic_events(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> DomainResult<Vec<AcademicEvent>>;
}

/// Deadline Extension Repository Port
#[async_trait]
pub trait DeadlineExtensionRepository: Send + Sync {
    async fn create(&self, extension: &DeadlineExtension) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<DeadlineExtension>>;
    async fn update(&self, extension: &DeadlineExtension) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: ExtensionListParams,
    ) -> DomainResult<PaginatedResult<DeadlineExtension>>;
    async fn get_by_deadline(&self, deadline_id: EntityId) -> DomainResult<Vec<DeadlineExtension>>;
    async fn get_pending(
        &self,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<DeadlineExtension>>;
}

/// Attendance Repository Port
#[async_trait]
pub trait AttendanceRepository: Send + Sync {
    async fn create(&self, record: &AttendanceRecord) -> DomainResult<()>;
    async fn bulk_create(&self, records: Vec<AttendanceRecord>) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<AttendanceRecord>>;
    async fn update(&self, record: &AttendanceRecord) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: AttendanceListParams,
    ) -> DomainResult<PaginatedResult<AttendanceRecord>>;
    async fn get_student_attendance(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        params: AttendanceDateRangeParams,
    ) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_course_attendance(
        &self,
        course_id: EntityId,
        date: NaiveDate,
    ) -> DomainResult<Vec<AttendanceRecord>>;
    async fn get_student_summary(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        params: AttendanceDateRangeParams,
    ) -> DomainResult<AttendanceSummary>;
    async fn get_course_summary(
        &self,
        course_id: EntityId,
        params: AttendanceDateRangeParams,
    ) -> DomainResult<CourseAttendanceSummary>;
    async fn check_exists(
        &self,
        student_id: EntityId,
        course_id: EntityId,
        date: NaiveDate,
    ) -> DomainResult<bool>;
}

/// Notification Repository Port
#[async_trait]
pub trait NotificationRepository: Send + Sync {
    async fn create(&self, notification: &Notification) -> DomainResult<()>;
    async fn bulk_create(&self, notifications: Vec<Notification>) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Notification>>;
    async fn update(&self, notification: &Notification) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: NotificationListParams,
    ) -> DomainResult<PaginatedResult<Notification>>;
    async fn get_unread_count(&self, user_id: EntityId) -> DomainResult<u32>;
    async fn mark_as_read(&self, id: EntityId) -> DomainResult<()>;
    async fn mark_all_as_read(&self, user_id: EntityId) -> DomainResult<u32>;
}

/// Blog Repository Port
#[async_trait]
pub trait BlogRepository: Send + Sync {
    async fn create(&self, post: &BlogPost) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<BlogPost>>;
    async fn update(&self, post: &BlogPost) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: BlogListParams) -> DomainResult<PaginatedResult<BlogPost>>;
    async fn get_by_author(&self, author_id: EntityId) -> DomainResult<Vec<BlogPost>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<BlogPost>>;
}

/// Certificate Repository Port
#[async_trait]
pub trait CertificateRepository: Send + Sync {
    async fn create(&self, certificate: &Certificate) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Certificate>>;
    async fn update(&self, certificate: &Certificate) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: CertificateListParams) -> DomainResult<PaginatedResult<Certificate>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Certificate>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Certificate>>;
}

/// Discussion Repository Port
#[async_trait]
pub trait DiscussionRepository: Send + Sync {
    async fn create_thread(&self, thread: &DiscussionThread) -> DomainResult<()>;
    async fn get_thread_by_id(&self, id: EntityId) -> DomainResult<Option<DiscussionThread>>;
    async fn update_thread(&self, thread: &DiscussionThread) -> DomainResult<()>;
    async fn delete_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn list_threads(&self, params: ThreadListParams) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn create_post(&self, post: &DiscussionPost) -> DomainResult<()>;
    async fn get_post_by_id(&self, id: EntityId) -> DomainResult<Option<DiscussionPost>>;
    async fn list_posts(&self, params: PostListParams) -> DomainResult<PaginatedResult<DiscussionPost>>;
    async fn create_reaction(&self, reaction: &DiscussionReaction) -> DomainResult<()>;
    async fn get_reactions(&self, post_id: EntityId) -> DomainResult<Vec<DiscussionReaction>>;
}

/// Email Service Port
#[async_trait]
pub trait EmailService: Send + Sync {
    async fn send_email(&self, to: &[String], subject: &str, body: &str, is_html: bool) -> DomainResult<()>;
}

/// SMS Service Port
#[async_trait]
pub trait SmsService: Send + Sync {
    async fn send_sms(&self, to: &str, message: &str) -> DomainResult<()>;
    async fn send_whatsapp(&self, to: &str, message: &str) -> DomainResult<()>;
}