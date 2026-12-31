//! Repository implementations

use application::ports::StudentAccountRepository;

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

pub use assignment::*;
pub use assignment_question::*;
pub use blog::*;
pub use certificate::*;
pub use course::*;
pub use course_requirement::*;
pub use discussion::*;
pub use eligibility_rule::*;
pub use enrollment::*;
pub use examination::*;
pub use grade::*;
pub use invoice::*;
pub use lecturer::*;
pub use payment::*;
pub use receipt::*;
pub use student::*;
pub use student_account::*;
pub use stubs::*;
pub use user::*;


