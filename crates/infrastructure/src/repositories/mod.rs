//! Repository implementations

pub mod assignment;
pub mod assignment_question;
pub mod blog;
pub mod certificate;
pub mod course;
pub mod course_requirement;
pub mod discussion;
pub mod eligibility_rule;
pub mod enrollment;
pub mod examination;
pub mod grade;
pub mod invoice;
pub mod lecturer;
pub mod payment;
pub mod receipt;
pub mod student;
pub mod student_account;
pub mod stubs;
pub mod user;
pub mod worker;

// Re-export implementations only (traits are defined in application::ports)
pub use assignment::AssignmentRepositoryImpl;
pub use assignment_question::AssignmentQuestionRepositoryImpl;
pub use blog::BlogRepositoryImpl;
pub use certificate::CertificateRepositoryImpl;
pub use course::CourseRepositoryImpl;
pub use course_requirement::CourseRequirementRepositoryImpl;
pub use discussion::DiscussionRepositoryImpl;
pub use eligibility_rule::EligibilityRuleRepositoryImpl;
pub use enrollment::EnrollmentRepositoryImpl;
pub use examination::ExaminationRepositoryImpl;
pub use grade::GradeRepositoryImpl;
pub use invoice::InvoiceRepositoryImpl;
pub use lecturer::LecturerRepositoryImpl;
pub use payment::PaymentRepositoryImpl;
pub use receipt::ReceiptRepositoryImpl;
pub use student::StudentRepositoryImpl;
pub use student_account::StudentAccountRepositoryImpl;
pub use stubs::*;
pub use user::UserRepositoryImpl;
pub use worker::WorkerRepositoryImpl;


