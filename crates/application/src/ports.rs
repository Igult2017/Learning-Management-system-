//! Application Ports - Repository interfaces and external service contracts

use crate::common::{
    AccountFilters, AccountListParams, AssignmentFilters, AssignmentListParams, AttemptFilters,
    AttemptListParams, AttendanceDateRangeParams, AttendanceFilters, AttendanceListParams,
    AuditLogFilters, AuditLogListParams, ApplicationFilters, ApplicationListParams,
    BudgetFilters, BudgetListParams, CalendarParams, ChartOfAccountsFilters,
    ChartOfAccountsListParams, CourseFilters, CourseListParams,
    CreateCourseRequirementCommand, CreateEligibilityRuleCommand,
    CreatePostCommand, CreateThreadCommand, DeadlineFilters, DeadlineListParams,
    DepartmentFilters, DepartmentListParams, EnrollmentFilters, EnrollmentListParams,
    ExaminationFilters, ExaminationListParams, ExtensionFilters, ExtensionListParams,
    FacultyFilters, FacultyListParams, FeeStructureFilters, FeeStructureListParams,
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
    ProgramFilters, ProgramListParams,
    QuestionBankFilters, QuestionBankListParams,
    QuizAttemptFilters, QuizAttemptListParams,
    QuizFilters, QuizListParams,
    ReceiptFilters, ReceiptListParams,
    ScholarshipFilters, ScholarshipListParams,
    SponsorFilters, SponsorListParams,
    PayrollRecordFilters, PayrollRecordListParams,
    SupplierFilters, SupplierListParams,
    PurchaseOrderFilters, PurchaseOrderListParams,
    StudentFilters, StudentListParams,
    SubmissionFilters, SubmissionListParams,
    ThreadFilters, ThreadListParams, ThreadSearchParams, ThreadSort,
    UpdateCourseRequirementCommand, UpdateEligibilityRuleCommand,
    UpdatePostCommand, UpdateThreadCommand,
    UserFilters, UserListParams,
    CourseRequirementListParams, EligibilityRuleListParams,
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

/// Examination Attempt Repository Port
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
    async fn list(
        &self,
        params: EnrollmentListParams,
    ) -> DomainResult<PaginatedResult<CourseEnrollment>>;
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
    async fn list_by_assignment(&self, assignment_id: EntityId) -> DomainResult<Vec<AssignmentQuestion>>;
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

/// Group Repository Port - groups/teams for collaborative learning
#[async_trait]
pub trait GroupRepository: Send + Sync {
    async fn create(&self, group: &Group) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Group>>;
    async fn update(&self, group: &Group) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: GroupListParams,
    ) -> DomainResult<PaginatedResult<Group>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Group>>;
    async fn get_by_lesson(&self, lesson_id: EntityId) -> DomainResult<Vec<Group>>;
    async fn get_by_instructor(&self, instructor_id: EntityId) -> DomainResult<Vec<Group>>;
}

/// Group Member Repository Port
#[async_trait]
pub trait GroupMemberRepository: Send + Sync {
    async fn create(&self, member: &GroupMember) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<GroupMember>>;
    async fn get_by_group(&self, group_id: EntityId) -> DomainResult<Vec<GroupMember>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<GroupMember>>;
    async fn update(&self, member: &GroupMember) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn delete_by_group_and_student(
        &self,
        group_id: EntityId,
        student_id: EntityId,
    ) -> DomainResult<()>;
}

/// Group Discussion Repository Port
#[async_trait]
pub trait GroupDiscussionRepository: Send + Sync {
    async fn create(&self, discussion: &GroupDiscussion) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<GroupDiscussion>>;
    async fn update(&self, discussion: &GroupDiscussion) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: GroupDiscussionListParams,
    ) -> DomainResult<PaginatedResult<GroupDiscussion>>;
    async fn get_by_group(&self, group_id: EntityId) -> DomainResult<Vec<GroupDiscussion>>;
    async fn get_by_lesson(&self, lesson_id: EntityId) -> DomainResult<Vec<GroupDiscussion>>;
}

/// Group Discussion Post Repository Port
#[async_trait]
pub trait GroupDiscussionPostRepository: Send + Sync {
    async fn create(&self, post: &GroupDiscussionPost) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<GroupDiscussionPost>>;
    async fn update(&self, post: &GroupDiscussionPost) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_discussion(
        &self,
        discussion_id: EntityId,
    ) -> DomainResult<Vec<GroupDiscussionPost>>;
}

/// Late Penalty Repository Port
#[async_trait]
pub trait LatePenaltyRepository: Send + Sync {
    async fn create(&self, penalty: &LatePenalty) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<LatePenalty>>;
    async fn update(&self, penalty: &LatePenalty) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<LatePenalty>>;
    async fn get_by_assignment(
        &self,
        assignment_id: EntityId,
    ) -> DomainResult<Option<LatePenalty>>;
}

/// Discussion Settings Repository Port
#[async_trait]
pub trait DiscussionSettingsRepository: Send + Sync {
    async fn create(&self, settings: &DiscussionSettings) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<DiscussionSettings>>;
    async fn update(&self, settings: &DiscussionSettings) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<DiscussionSettings>>;
    async fn get_by_lesson(
        &self,
        lesson_id: EntityId,
    ) -> DomainResult<Option<DiscussionSettings>>;
}

/// Certificate Repository Port
#[async_trait]
pub trait CertificateRepository: Send + Sync {
    async fn create(&self, certificate: &Certificate) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Certificate>>;
    async fn update(&self, certificate: &Certificate) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self) -> DomainResult<Vec<Certificate>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<Certificate>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<Certificate>>;
    async fn get_by_number(&self, certificate_number: &str) -> DomainResult<Option<Certificate>>;
}

/// Blog Repository Port
#[async_trait]
pub trait BlogRepository: Send + Sync {
    async fn create(&self, post: &BlogPost) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<BlogPost>>;
    async fn get_by_slug(&self, slug: String) -> DomainResult<Option<BlogPost>>;
    async fn update(&self, post: &BlogPost) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: BlogListParams,
    ) -> DomainResult<PaginatedResult<BlogPost>>;
}

/// Question Repository Port - standalone questions reusable across courses
#[async_trait]
pub trait QuestionRepository: Send + Sync {
    async fn create(&self, question: &domain::entities::Question) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<domain::entities::Question>>;
    async fn update(&self, question: &domain::entities::Question) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: QuestionListParams) -> DomainResult<PaginatedResult<domain::entities::Question>>;
    async fn get_by_instructor(&self, instructor_id: EntityId) -> DomainResult<Vec<domain::entities::Question>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<domain::entities::Question>>;
    async fn get_by_type(&self, question_type: domain::enums::QuestionType) -> DomainResult<Vec<domain::entities::Question>>;
    async fn get_by_difficulty(&self, difficulty: domain::enums::QuestionDifficulty) -> DomainResult<Vec<domain::entities::Question>>;
}

/// Question Bank Repository Port - collections of questions
#[async_trait]
pub trait QuestionLibraryRepository: Send + Sync {
    async fn create(&self, bank: &domain::entities::QuestionBank) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<domain::entities::QuestionBank>>;
    async fn update(&self, bank: &domain::entities::QuestionBank) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: QuestionBankListParams) -> DomainResult<PaginatedResult<domain::entities::QuestionBank>>;
    async fn get_by_instructor(&self, instructor_id: EntityId) -> DomainResult<Vec<domain::entities::QuestionBank>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<domain::entities::QuestionBank>>;
}

/// Question Bank Question Repository Port - links questions to banks
#[async_trait]
pub trait QuestionBankQuestionRepository: Send + Sync {
    async fn create(&self, link: &domain::entities::QuestionBankQuestion) -> DomainResult<()>;
    async fn delete(&self, bank_id: EntityId, question_id: EntityId) -> DomainResult<()>;
    async fn list_by_bank(&self, bank_id: EntityId) -> DomainResult<Vec<domain::entities::Question>>;
    async fn list_by_question(&self, question_id: EntityId) -> DomainResult<Vec<domain::entities::QuestionBank>>;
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

/// Fee Structure Repository Port
#[async_trait]
pub trait FeeStructureRepository: Send + Sync {
    async fn create(&self, fee: &FeeStructure) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FeeStructure>>;
    async fn update(&self, fee: &FeeStructure) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: FeeStructureListParams,
    ) -> DomainResult<PaginatedResult<FeeStructure>>;
    async fn get_by_program_and_year(
        &self,
        program_id: EntityId,
        academic_year_id: EntityId,
    ) -> DomainResult<Vec<FeeStructure>>;
}

/// Student Account Repository Port
#[async_trait]
pub trait StudentAccountRepository: Send + Sync {
    async fn create(&self, account: &StudentAccount) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<StudentAccount>>;
    async fn get_by_student_id(&self, student_id: EntityId)
        -> DomainResult<Option<StudentAccount>>;
    async fn update(&self, account: &StudentAccount) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: AccountListParams,
    ) -> DomainResult<PaginatedResult<StudentAccount>>;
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

/// FinancialCategory Repository Port
#[async_trait]
pub trait FinancialCategoryRepository: Send + Sync {
    async fn create(&self, category: &FinancialCategory) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FinancialCategory>>;
    async fn update(&self, category: &FinancialCategory) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: FinancialCategoryListParams,
    ) -> DomainResult<PaginatedResult<FinancialCategory>>;
    async fn get_by_type(&self, category_type: &str) -> DomainResult<Vec<FinancialCategory>>;
}

/// FinancialItem Repository Port
#[async_trait]
pub trait FinancialItemRepository: Send + Sync {
    async fn create(&self, item: &FinancialItem) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<FinancialItem>>;
    async fn update(&self, item: &FinancialItem) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: FinancialItemListParams,
    ) -> DomainResult<PaginatedResult<FinancialItem>>;
    async fn get_by_category(&self, category_id: EntityId) -> DomainResult<Vec<FinancialItem>>;
}

/// IncomeSource Repository Port
#[async_trait]
pub trait IncomeSourceRepository: Send + Sync {
    async fn create(&self, source: &IncomeSource) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<IncomeSource>>;
    async fn update(&self, source: &IncomeSource) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: IncomeSourceListParams,
    ) -> DomainResult<PaginatedResult<IncomeSource>>;
}

/// ChartOfAccounts Repository Port
#[async_trait]
pub trait ChartOfAccountsRepository: Send + Sync {
    async fn create(&self, account: &ChartOfAccounts) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<ChartOfAccounts>>;
    async fn update(&self, account: &ChartOfAccounts) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: ChartOfAccountsListParams,
    ) -> DomainResult<PaginatedResult<ChartOfAccounts>>;
    async fn get_by_type(&self, account_type: &str) -> DomainResult<Vec<ChartOfAccounts>>;
}

/// JournalEntry Repository Port
#[async_trait]
pub trait JournalEntryRepository: Send + Sync {
    async fn create(&self, entry: &JournalEntry) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<JournalEntry>>;
    async fn update(&self, entry: &JournalEntry) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: JournalEntryListParams,
    ) -> DomainResult<PaginatedResult<JournalEntry>>;
    async fn get_by_account(&self, account_id: EntityId) -> DomainResult<Vec<JournalEntry>>;
    async fn get_by_status(&self, status: &str) -> DomainResult<Vec<JournalEntry>>;
}

/// Budget Repository Port
#[async_trait]
pub trait BudgetRepository: Send + Sync {
    async fn create(&self, budget: &Budget) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Budget>>;
    async fn update(&self, budget: &Budget) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: BudgetListParams) -> DomainResult<PaginatedResult<Budget>>;
    async fn get_by_year(&self, year: i32) -> DomainResult<Vec<Budget>>;
}

/// BudgetAllocation Repository Port
#[async_trait]
pub trait BudgetAllocationRepository: Send + Sync {
    async fn create(&self, allocation: &BudgetAllocation) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<BudgetAllocation>>;
    async fn update(&self, allocation: &BudgetAllocation) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn get_by_budget(&self, budget_id: EntityId) -> DomainResult<Vec<BudgetAllocation>>;
}

/// Scholarship Repository Port
#[async_trait]
pub trait ScholarshipRepository: Send + Sync {
    async fn create(&self, scholarship: &Scholarship) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Scholarship>>;
    async fn update(&self, scholarship: &Scholarship) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: ScholarshipListParams,
    ) -> DomainResult<PaginatedResult<Scholarship>>;
    async fn get_by_status(&self, status: &str) -> DomainResult<Vec<Scholarship>>;
}

/// Sponsor Repository Port
#[async_trait]
pub trait SponsorRepository: Send + Sync {
    async fn create(&self, sponsor: &Sponsor) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Sponsor>>;
    async fn update(&self, sponsor: &Sponsor) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: SponsorListParams) -> DomainResult<PaginatedResult<Sponsor>>;
}

/// SponsorshipAllocation Repository Port
#[async_trait]
pub trait SponsorshipAllocationRepository: Send + Sync {
    async fn create(&self, allocation: &SponsorshipAllocation) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<SponsorshipAllocation>>;
    async fn update(&self, allocation: &SponsorshipAllocation) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn get_by_sponsor(&self, sponsor_id: EntityId) -> DomainResult<Vec<SponsorshipAllocation>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<SponsorshipAllocation>>;
}

/// PayrollRecord Repository Port
#[async_trait]
pub trait PayrollRecordRepository: Send + Sync {
    async fn create(&self, payroll: &PayrollRecord) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<PayrollRecord>>;
    async fn update(&self, payroll: &PayrollRecord) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: PayrollRecordListParams,
    ) -> DomainResult<PaginatedResult<PayrollRecord>>;
    async fn get_by_staff(&self, staff_id: EntityId) -> DomainResult<Vec<PayrollRecord>>;
    async fn get_by_status(&self, status: &str) -> DomainResult<Vec<PayrollRecord>>;
}

/// Supplier Repository Port
#[async_trait]
pub trait SupplierRepository: Send + Sync {
    async fn create(&self, supplier: &Supplier) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<Supplier>>;
    async fn update(&self, supplier: &Supplier) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(&self, params: SupplierListParams) -> DomainResult<PaginatedResult<Supplier>>;
}

/// PurchaseOrder Repository Port
#[async_trait]
pub trait PurchaseOrderRepository: Send + Sync {
    async fn create(&self, order: &PurchaseOrder) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<PurchaseOrder>>;
    async fn update(&self, order: &PurchaseOrder) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: PurchaseOrderListParams,
    ) -> DomainResult<PaginatedResult<PurchaseOrder>>;
    async fn get_by_supplier(&self, supplier_id: EntityId) -> DomainResult<Vec<PurchaseOrder>>;
    async fn get_by_status(&self, status: &str) -> DomainResult<Vec<PurchaseOrder>>;
}

/// Audit Log Repository Port
#[async_trait]
pub trait AuditLogRepository: Send + Sync {
    async fn create(&self, log: &AuditLog) -> DomainResult<()>;
    async fn list(&self, params: AuditLogListParams) -> DomainResult<PaginatedResult<AuditLog>>;
    async fn get_by_entity(
        &self,
        entity_type: &str,
        entity_id: EntityId,
    ) -> DomainResult<Vec<AuditLog>>;
    async fn get_by_user(&self, user_id: EntityId) -> DomainResult<Vec<AuditLog>>;
}

/// External Service Ports

/// Email Service Port
#[async_trait]
pub trait EmailService: Send + Sync {
    async fn send(
        &self,
        to: &[String],
        subject: &str,
        body: &str,
        is_html: bool,
    ) -> DomainResult<()>;
    async fn send_with_attachments(
        &self,
        to: &[String],
        subject: &str,
        body: &str,
        is_html: bool,
        attachments: Vec<EmailAttachment>,
    ) -> DomainResult<()>;
    async fn send_template(
        &self,
        template: &str,
        to: &[String],
        variables: HashMap<String, String>,
    ) -> DomainResult<()>;
}

/// SMS Service Port
#[async_trait]
pub trait SmsService: Send + Sync {
    async fn send(&self, to: &str, message: &str) -> DomainResult<()>;
    async fn send_bulk(&self, recipients: &[(String, String)], message: &str) -> DomainResult<()>;
    async fn send_whatsapp(&self, to: &str, message: &str) -> DomainResult<()>;
    async fn send_bulk_whatsapp(&self, recipients: &[(String, String)], message: &str) -> DomainResult<()>;
}

/// File Storage Port
#[async_trait]
pub trait FileStorage: Send + Sync {
    async fn upload(&self, path: &str, content: &[u8], content_type: &str) -> DomainResult<String>;
    async fn download(&self, path: &str) -> DomainResult<Vec<u8>>;
    async fn delete(&self, path: &str) -> DomainResult<()>;
    async fn get_download_url(&self, path: &str, expires_in: u64) -> DomainResult<String>;
    async fn get_upload_url(
        &self,
        path: &str,
        content_type: &str,
        expires_in: u64,
    ) -> DomainResult<String>;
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
    async fn get_set(
        &self,
        key: &str,
        value: &str,
        ttl: Option<u64>,
    ) -> DomainResult<Option<String>>;
}

/// Message Queue Port
#[async_trait]
pub trait MessageQueue: Send + Sync {
    async fn publish(&self, subject: &str, payload: &[u8]) -> DomainResult<()>;
    async fn subscribe(
        &self,
        subject: &str,
        handler: Box<dyn Fn(&[u8]) -> DomainResult<()> + Send + Sync>,
    ) -> DomainResult<()>;
    async fn request(
        &self,
        subject: &str,
        payload: &[u8],
        timeout: std::time::Duration,
    ) -> DomainResult<Vec<u8>>;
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

/// Password Reset Store Port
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

/// Email Verification Store Port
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

/// Rate Limiter Port
#[async_trait]
pub trait RateLimiter: Send + Sync {
    async fn check_rate_limit(
        &self,
        key: &str,
        limit: u32,
        window_seconds: u64,
    ) -> DomainResult<bool>;
    async fn increment(&self, key: &str, window_seconds: u64) -> DomainResult<u32>;
    async fn reset(&self, key: &str) -> DomainResult<()>;
}

/// Search Port
#[async_trait]
pub trait SearchService: Send + Sync {
    async fn index_document(
        &self,
        index: &str,
        id: &str,
        document: serde_json::Value,
    ) -> DomainResult<()>;
    async fn delete_document(&self, index: &str, id: &str) -> DomainResult<()>;
    async fn search(
        &self,
        index: &str,
        query: &str,
        filters: HashMap<String, String>,
        pagination: Pagination,
    ) -> DomainResult<SearchResults>;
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
    pub questions: Vec<AssignmentQuestion>,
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

/// Discussion Thread with details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionThreadWithDetails {
    pub thread: DiscussionThread,
    pub author_name: Option<String>,
    pub course_name: Option<String>,
    pub post_count: u32,
    pub is_subscribed: bool,
    pub user_reaction: Option<ReactionType>,
}

/// Discussion Post with details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionPostWithDetails {
    pub post: DiscussionPost,
    pub author_name: Option<String>,
    pub author_role: Option<UserRole>,
    pub reaction_counts: std::collections::HashMap<ReactionType, u32>,
    pub user_reaction: Option<ReactionType>,
    pub replies: Vec<DiscussionPostWithDetails>,
    pub is_solution: bool,
}

/// Discussion Repository Port
#[async_trait]
pub trait DiscussionRepository: Send + Sync {
    async fn create_thread(&self, thread: &DiscussionThread) -> DomainResult<()>;
    async fn get_thread(&self, id: EntityId) -> DomainResult<Option<DiscussionThread>>;
    async fn update_thread(&self, thread: &DiscussionThread) -> DomainResult<()>;
    async fn delete_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn list_threads(
        &self,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn get_course_threads(
        &self,
        course_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn get_student_threads(
        &self,
        student_id: EntityId,
        params: ThreadListParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn pin_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn unpin_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn lock_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn unlock_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn resolve_thread(&self, id: EntityId) -> DomainResult<()>;
    async fn get_thread_with_details(
        &self,
        id: EntityId,
        user_id: Option<EntityId>,
    ) -> DomainResult<Option<DiscussionThreadWithDetails>>;

    async fn create_post(&self, post: &DiscussionPost) -> DomainResult<()>;
    async fn get_post(&self, id: EntityId) -> DomainResult<Option<DiscussionPost>>;
    async fn update_post(&self, post: &DiscussionPost) -> DomainResult<()>;
    async fn delete_post(&self, id: EntityId) -> DomainResult<()>;
    async fn list_thread_posts(
        &self,
        thread_id: EntityId,
        params: PostListParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>>;
    async fn mark_as_solution(&self, post_id: EntityId) -> DomainResult<()>;
    async fn get_thread_posts_with_details(
        &self,
        thread_id: EntityId,
        user_id: Option<EntityId>,
        params: PostListParams,
    ) -> DomainResult<PaginatedResult<DiscussionPostWithDetails>>;

    async fn add_reaction(&self, reaction: &DiscussionReaction) -> DomainResult<()>;
    async fn remove_reaction(&self, post_id: EntityId, user_id: EntityId) -> DomainResult<()>;
    async fn get_post_reactions(&self, post_id: EntityId) -> DomainResult<Vec<DiscussionReaction>>;

    async fn subscribe_to_thread(&self, thread_id: EntityId, user_id: EntityId)
        -> DomainResult<()>;
    async fn unsubscribe_from_thread(
        &self,
        thread_id: EntityId,
        user_id: EntityId,
    ) -> DomainResult<()>;
    async fn get_thread_subscribers(&self, thread_id: EntityId) -> DomainResult<Vec<EntityId>>;
    async fn is_subscribed(&self, thread_id: EntityId, user_id: EntityId) -> DomainResult<bool>;

    async fn search_threads(
        &self,
        params: ThreadSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionThread>>;
    async fn search_posts(
        &self,
        params: PostSearchParams,
    ) -> DomainResult<PaginatedResult<DiscussionPost>>;
}

/// CourseApplication Repository Port
#[async_trait]
pub trait CourseApplicationRepository: Send + Sync {
    async fn create(&self, application: &CourseApplication) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseApplication>>;
    async fn update(&self, application: &CourseApplication) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: ApplicationListParams,
    ) -> DomainResult<PaginatedResult<CourseApplication>>;
    async fn get_by_student(&self, student_id: EntityId) -> DomainResult<Vec<CourseApplication>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<CourseApplication>>;
    async fn get_by_status(&self, status: &str) -> DomainResult<Vec<CourseApplication>>;
}

/// ApplicationDocument Repository Port
#[async_trait]
pub trait ApplicationDocumentRepository: Send + Sync {
    async fn create(&self, document: &ApplicationDocument) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<ApplicationDocument>>;
    async fn update(&self, document: &ApplicationDocument) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: ApplicationListParams,
    ) -> DomainResult<PaginatedResult<ApplicationDocument>>;
    async fn get_by_application(
        &self,
        application_id: EntityId,
    ) -> DomainResult<Vec<ApplicationDocument>>;
}

/// EligibilityRule Repository Port
#[async_trait]
pub trait EligibilityRuleRepository: Send + Sync {
    async fn create(&self, rule: &EligibilityRule) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<EligibilityRule>>;
    async fn update(&self, rule: &EligibilityRule) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: EligibilityRuleListParams,
    ) -> DomainResult<PaginatedResult<EligibilityRule>>;
    async fn get_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<EligibilityRule>>;
}

/// CourseRequirement Repository Port
#[async_trait]
pub trait CourseRequirementRepository: Send + Sync {
    async fn create(&self, requirement: &CourseRequirement) -> DomainResult<()>;
    async fn get_by_id(&self, id: EntityId) -> DomainResult<Option<CourseRequirement>>;
    async fn update(&self, requirement: &CourseRequirement) -> DomainResult<()>;
    async fn delete(&self, id: EntityId) -> DomainResult<()>;
    async fn list(
        &self,
        params: CourseRequirementListParams,
    ) -> DomainResult<PaginatedResult<CourseRequirement>>;
    async fn get_by_course(
        &self,
        course_id: EntityId,
    ) -> DomainResult<Vec<CourseRequirement>>;
}
