//! Domain Entity Tests

use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    EntityId,
};

#[test]
fn test_user_creation() {
    let email = Email::new("test@example.com").unwrap();
    let password_hash = PasswordHash::new("hashed").unwrap();
    
    let user = User::new(
        email.clone(),
        password_hash.clone(),
        "John".to_string(),
        "Doe".to_string(),
        UserRole::Student,
    );

    assert_eq!(user.email, email);
    assert_eq!(user.first_name, "John");
    assert_eq!(user.last_name, "Doe");
    assert_eq!(user.role, UserRole::Student);
    assert_eq!(user.status, UserStatus::Active);
    assert!(!user.email_verified);
    assert_eq!(user.full_name(), "John Doe");
    assert!(user.can_login() == false); // not verified
}

#[test]
fn test_user_login_tracking() {
    let email = Email::new("test@example.com").unwrap();
    let password_hash = PasswordHash::new("hashed").unwrap();
    
    let mut user = User::new(
        email,
        password_hash,
        "John".to_string(),
        "Doe".to_string(),
        UserRole::Student,
    );

    user.email_verified = true;
    assert!(user.can_login());

    user.record_failed_login();
    assert_eq!(user.failed_login_attempts, 1);

    // After 5 failed attempts, account should be locked
    for _ in 1..5 {
        user.record_failed_login();
    }
    assert!(user.is_locked());
    assert!(!user.can_login());

    user.record_successful_login();
    assert_eq!(user.failed_login_attempts, 0);
    assert!(!user.is_locked());
    assert!(user.last_login.is_some());
}

#[test]
fn test_student_creation() {
    let user = User::new(
        Email::new("student@test.com").unwrap(),
        PasswordHash::new("hashed").unwrap(),
        "Jane".to_string(),
        "Smith".to_string(),
        UserRole::Student,
    );

    let student = Student::new(
        user.id,
        RegistrationNumber::new("STU2024001").unwrap(),
        chrono::NaiveDate::from_ymd_opt(2000, 1, 15).unwrap(),
        Gender::Female,
        "Nigerian".to_string(),
        Some("123 Main St".to_string()),
        Some(EmergencyContact {
            name: "John Smith".to_string(),
            relationship: "Father".to_string(),
            phone: PhoneNumber::new("+2348012345678").unwrap(),
            email: Some(Email::new("parent@test.com").unwrap()),
        }),
        chrono::NaiveDate::from_ymd_opt(2024, 9, 1).unwrap(),
    );

    assert_eq!(student.user_id, user.id);
    assert_eq!(student.registration_number.as_str(), "STU2024001");
    assert_eq!(student.gender, Gender::Female);
    assert_eq!(student.current_status, StudentStatus::Active);
}

#[test]
fn test_course_creation() {
    let course = Course::new(
        EntityId::new(),
        CourseCode::new("CSC101").unwrap(),
        "Introduction to Computer Science".to_string(),
        Some("Fundamentals of programming".to_string()),
        CreditHours::new(3).unwrap(),
        CourseType::Core,
        CourseLevel::Level100,
    );

    assert_eq!(course.code.as_str(), "CSC101");
    assert_eq!(course.name, "Introduction to Computer Science");
    assert_eq!(course.credits.as_u8(), 3);
    assert_eq!(course.course_type, CourseType::Core);
    assert_eq!(course.level, CourseLevel::Level100);
    assert_eq!(course.status, CourseStatus::Draft);
}

#[test]
fn test_course_module_and_lesson() {
    let course_id = EntityId::new();
    let module = CourseModule::new(
        course_id,
        "Module 1: Variables and Types".to_string(),
        Some("Learn about variables".to_string()),
    );

    assert_eq!(module.course_id, course_id);
    assert_eq!(module.title, "Module 1: Variables and Types");
    assert!(!module.is_published);

    let lesson = Lesson::new(
        module.id,
        "Lesson 1.1: What is a Variable?".to_string(),
        Some("Understanding variables".to_string()),
    );

    assert_eq!(lesson.module_id, module.id);
    assert_eq!(lesson.title, "Lesson 1.1: What is a Variable?");
    assert!(!lesson.is_published);
    assert!(!lesson.requires_completion);
}

#[test]
fn test_discussion_thread() {
    let thread = DiscussionThread::new(
        EntityId::new(),
        EntityId::new(),
        "How to declare a variable in Rust?".to_string(),
        "I'm new to Rust and need help with variable declaration.".to_string(),
    );

    assert_eq!(thread.title, "How to declare a variable in Rust?");
    assert!(!thread.is_pinned);
    assert!(!thread.is_locked);
    assert_eq!(thread.status, DiscussionStatus::Open);
    assert_eq!(thread.view_count, 0);
    assert_eq!(thread.reply_count, 0);
}

#[test]
fn test_discussion_post_and_reaction() {
    let thread_id = EntityId::new();
    let author_id = EntityId::new();

    let post = DiscussionPost::new(
        thread_id,
        author_id,
        "Use `let mut x = 5;` for mutable variables.".to_string(),
    );

    assert_eq!(post.thread_id, thread_id);
    assert_eq!(post.author_id, author_id);
    assert!(!post.is_solution);
    assert_eq!(post.like_count, 0);

    let reaction = DiscussionReaction::new(
        post.id,
        EntityId::new(),
        ReactionType::Helpful,
    );

    assert_eq!(reaction.post_id, post.id);
    assert_eq!(reaction.reaction_type, ReactionType::Helpful);
}

#[test]
fn test_assignment() {
    let assignment = Assignment::new(
        EntityId::new(),
        EntityId::new(),
        "Homework 1: Hello World".to_string(),
        "Write a Hello World program".to_string(),
        chrono::Utc::now() + chrono::Duration::days(7),
    );

    assert_eq!(assignment.title, "Homework 1: Hello World");
    assert_eq!(assignment.max_score, 100);
    assert_eq!(assignment.status, AssignmentStatus::Draft);
    assert!(!assignment.allow_resubmission);
}

#[test]
fn test_value_objects() {
    // Test Email
    let email = Email::new("test@example.com").unwrap();
    assert_eq!(email.as_str(), "test@example.com");
    assert!(Email::new("invalid").is_err());

    // Test PhoneNumber
    let phone = PhoneNumber::new("+2348012345678").unwrap();
    assert_eq!(phone.as_str(), "+2348012345678");

    // Test CourseCode
    let code = CourseCode::new("CSC101").unwrap();
    assert_eq!(code.as_str(), "CSC101");

    // Test RegistrationNumber
    let reg = RegistrationNumber::new("STU2024001").unwrap();
    assert_eq!(reg.as_str(), "STU2024001");

    // Test CreditHours
    let credits = CreditHours::new(3).unwrap();
    assert_eq!(credits.as_u8(), 3);
    assert!(CreditHours::new(0).is_err());
    assert!(CreditHours::new(13).is_err());

    // Test Percentage
    let pct = Percentage::new(85.5).unwrap();
    assert_eq!(pct.value(), 85.5);
    assert!(Percentage::new(101.0).is_err());
}