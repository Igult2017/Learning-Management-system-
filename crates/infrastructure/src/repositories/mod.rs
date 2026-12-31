//! Repository implementations

use application::ports::StudentAccountRepository;

pub mod assignment;
pub mod blog;
pub mod certificate;
pub mod course;
pub mod discussion;
pub mod enrollment;
pub mod examination;
pub mod grade;
pub mod lecturer;
pub mod student;
pub mod student_account;
pub mod stubs;
pub mod user;

pub use assignment::*;
pub use blog::*;
pub use certificate::*;
pub use course::*;
pub use discussion::*;
pub use enrollment::*;
pub use examination::*;
pub use grade::*;
pub use lecturer::*;
pub use student::*;
pub use student_account::*;
pub use stubs::*;
pub use user::*;


