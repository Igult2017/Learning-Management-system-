//! Stub repository implementations for types referenced by the worker
//! but not yet fully implemented. These are minimal structs that exist
//! to satisfy type references in worker main.rs.

use domain::{
    entities::*,
    value_objects::EntityId,
};
use sqlx::PgPool;
use std::sync::Arc;

macro_rules! stub_repo {
    ($name:ident) => {
        #[derive(Clone)]
        pub struct $name {
            pool: Arc<PgPool>,
        }

        impl $name {
            pub fn new(pool: PgPool) -> Self {
                Self { pool: Arc::new(pool) }
            }
        }
    };
}

stub_repo!(AssignmentAttachmentRepositoryImpl);
stub_repo!(AssignmentSubmissionRepositoryImpl);
stub_repo!(ExaminationQuestionRepositoryImpl);
stub_repo!(ExaminationAttemptRepositoryImpl);
stub_repo!(StudentAnswerRepositoryImpl);
stub_repo!(QuizRepositoryImpl);
stub_repo!(QuizQuestionRepositoryImpl);
stub_repo!(QuizAttemptRepositoryImpl);
stub_repo!(QuizAnswerRepositoryImpl);
stub_repo!(DeadlineRepositoryImpl);
stub_repo!(DeadlineExtensionRepositoryImpl);
stub_repo!(AttendanceRepositoryImpl);
stub_repo!(NotificationRepositoryImpl);
stub_repo!(FeeStructureRepositoryImpl);
stub_repo!(InvoiceRepositoryImpl);
stub_repo!(PaymentRepositoryImpl);
stub_repo!(ReceiptRepositoryImpl);
stub_repo!(AuditLogRepositoryImpl);
stub_repo!(GradeRepositoryImpl);
stub_repo!(AnnouncementRepositoryImpl);
stub_repo!(BankQuestionRepositoryImpl);
stub_repo!(FacultyRepositoryImpl);
stub_repo!(DepartmentRepositoryImpl);
stub_repo!(ProgramRepositoryImpl);
stub_repo!(AcademicYearRepositoryImpl);
stub_repo!(SemesterRepositoryImpl);
stub_repo!(CourseModuleRepositoryImpl);
stub_repo!(LessonRepositoryImpl);
stub_repo!(LearningMaterialRepositoryImpl);
stub_repo!(LessonProgressRepositoryImpl);
stub_repo!(CourseAnnouncementRepositoryImpl);
stub_repo!(FinancialCategoryRepositoryImpl);
stub_repo!(FinancialItemRepositoryImpl);
stub_repo!(IncomeSourceRepositoryImpl);
stub_repo!(ChartOfAccountsRepositoryImpl);
stub_repo!(JournalEntryRepositoryImpl);
stub_repo!(BudgetRepositoryImpl);
stub_repo!(BudgetAllocationRepositoryImpl);
stub_repo!(ScholarshipRepositoryImpl);
stub_repo!(SponsorRepositoryImpl);
stub_repo!(SponsorshipAllocationRepositoryImpl);
stub_repo!(PayrollRecordRepositoryImpl);
stub_repo!(SupplierRepositoryImpl);
stub_repo!(PurchaseOrderRepositoryImpl);
stub_repo!(CourseApplicationRepositoryImpl);
stub_repo!(ApplicationDocumentRepositoryImpl);
stub_repo!(EligibilityRuleRepositoryImpl);
stub_repo!(CourseRequirementRepositoryImpl);
