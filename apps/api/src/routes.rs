//! API Route Definitions

use crate::handlers;
use crate::middleware::{require_permission, require_role};
use crate::state::AppState;
use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};
use domain::enums::UserRole;
use application::services::auth::Permission;

/// Authentication routes
pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(handlers::auth::register))
        .route("/login", post(handlers::auth::login))
        .route("/logout", post(handlers::auth::logout))
        .route("/refresh", post(handlers::auth::refresh_token))
        .route("/forgot-password", post(handlers::auth::forgot_password))
        .route("/reset-password", post(handlers::auth::reset_password))
        .route("/verify-email", post(handlers::auth::verify_email))
        .route("/change-password", put(handlers::auth::change_password))
        .route("/me", get(handlers::auth::get_current_user))
        .route("/me", put(handlers::auth::update_profile))
}

/// User routes
pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::users::list_users))
        .route("/", post(handlers::users::create_user))
        .route("/:id", get(handlers::users::get_user))
        .route("/:id", put(handlers::users::update_user))
        .route("/:id", delete(handlers::users::delete_user))
        .route("/:id/roles", put(handlers::users::assign_role))
        .route("/:id/roles/:role", delete(handlers::users::revoke_role))
}

/// Student routes
pub fn student_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::students::list_students))
        .route("/", post(handlers::students::create_student))
        .route("/:id", get(handlers::students::get_student))
        .route("/:id", put(handlers::students::update_student))
        .route("/:id", delete(handlers::students::delete_student))
        .route("/:id/enrollments", get(handlers::students::get_enrollments))
        .route("/:id/transcript", get(handlers::students::get_transcript))
        .route(
            "/:id/progress/:course_id",
            get(handlers::students::get_progress),
        )
        .route("/:id/enroll", post(handlers::students::enroll))
        .route(
            "/:id/drop/:enrollment_id",
            post(handlers::students::drop_course),
        )
        .route("/:id/status", put(handlers::students::update_status))
}

/// Enrollment application routes
pub fn enrollment_application_routes() -> Router<AppState> {
    Router::new()
        .route("/applications", post(handlers::enrollment_applications::submit_application))
        .route("/applications", get(handlers::enrollment_applications::list_applications))
        .route(
            "/applications/:id",
            get(handlers::enrollment_applications::get_application),
        )
        .route(
            "/applications/:id/review",
            post(handlers::enrollment_applications::review_application),
        )
        .route(
            "/applications/:id/approve",
            post(handlers::enrollment_applications::approve_application),
        )
        .route(
            "/applications/:id/reject",
            post(handlers::enrollment_applications::reject_application),
        )
        .route(
            "/applications/:id/payment/request",
            post(handlers::enrollment_applications::request_payment),
        )
        .route(
            "/applications/:id/payment/verify",
            post(handlers::enrollment_applications::verify_payment),
        )
        .route(
            "/students/:student_id/applications",
            get(handlers::enrollment_applications::get_student_applications),
        )
        .route(
            "/courses/:course_id/applications",
            get(handlers::enrollment_applications::get_course_applications),
        )
        .route(
            "/applications/by-status",
            get(handlers::enrollment_applications::get_applications_by_status),
        )
        .route(
            "/applications/eligibility",
            get(handlers::enrollment_applications::evaluate_eligibility),
        )
        .route(
            "/applications/:id/documents",
            post(handlers::enrollment_applications::upload_application_document),
        )
        .route(
            "/applications/:id/documents",
            get(handlers::enrollment_applications::get_application_documents),
        )
        .route(
            "/admin/manual-enroll",
            post(handlers::enrollment_applications::admin_manual_enroll),
        )
        // Student-facing routes
        .route(
            "/student/payment/verify",
            post(handlers::enrollment_applications::student_verify_payment),
        )
        .route(
            "/student/password/set",
            post(handlers::enrollment_applications::student_set_password),
        )
        .route(
            "/student/applications/course/:course_id",
            get(handlers::enrollment_applications::get_student_application_status),
        )
}

/// Lecturer routes
pub fn lecturer_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::lecturers::list_lecturers))
        .route("/", post(handlers::lecturers::create_lecturer))
        .route("/:id", get(handlers::lecturers::get_lecturer))
        .route("/:id", put(handlers::lecturers::update_lecturer))
        .route("/:id", delete(handlers::lecturers::delete_lecturer))
        .route(
            "/:id/assignments",
            get(handlers::lecturers::get_assignments),
        )
}

/// Instructor Communication routes
pub fn instructor_communication_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/courses",
            get(handlers::instructor_communication::list_instructor_courses),
        )
        .route(
            "/courses/:course_id/students",
            get(handlers::instructor_communication::list_course_students),
        )
        .route(
            "/students",
            get(handlers::instructor_communication::list_all_instructor_students),
        )
        .route(
            "/communication/send",
            post(handlers::instructor_communication::send_communication),
        )
        .route(
            "/communication/history",
            get(handlers::instructor_communication::list_communication_history),
        )
        .route(
            "/communication/templates",
            get(handlers::instructor_communication::list_templates),
        )
        .route(
            "/communication/templates",
            post(handlers::instructor_communication::create_template),
        )
        // Instructor Blog routes
        .route("/blogs", get(handlers::instructor_blog::list_blogs))
        .route("/blogs", post(handlers::instructor_blog::create_blog))
        .route("/blogs/:blog_id", put(handlers::instructor_blog::update_blog))
        .route("/blogs/:blog_id", delete(handlers::instructor_blog::delete_blog))
        .route("/blogs/:blog_id/publish", post(handlers::instructor_blog::publish_blog))
        .route("/blogs/:blog_id/archive", post(handlers::instructor_blog::archive_blog))
        // Instructor Assignment routes
        .route("/assignments", post(handlers::instructor_assignment::create_assignment))
        .route("/assignments", get(handlers::instructor_assignment::list_assignments))
        .route("/assignments/:assignment_id", get(handlers::instructor_assignment::get_assignment))
        .route("/assignments/:assignment_id", put(handlers::instructor_assignment::update_assignment))
        .route("/assignments/:assignment_id", delete(handlers::instructor_assignment::delete_assignment))
    }

/// Worker routes
pub fn worker_routes() -> Router<AppState> {
    Router::new()
        .route("/dashboard", get(handlers::worker::get_dashboard))
        .route("/profile", get(handlers::worker::get_profile))
        .route("/profile", put(handlers::worker::update_profile))
        .route("/tasks", get(handlers::worker::list_tasks))
        .route("/tasks/:task_id", put(handlers::worker::update_task))
        .route("/schedule", get(handlers::worker::list_schedule))
        .route("/notifications", get(handlers::worker::list_notifications))
}

/// Finance routes
pub fn finance_routes() -> Router<AppState> {
    Router::new()
        .route("/fee-structures", get(handlers::finance::list_fee_structures))
        .route("/fee-structures", post(handlers::finance::create_fee_structure))
        .route("/invoices", get(handlers::finance::list_invoices))
        .route("/invoices/generate", post(handlers::finance::generate_invoices))
        .route("/payments", get(handlers::finance::list_payments))
        .route("/payments", post(handlers::finance::record_payment))
        .route("/payments/:payment_id/receipt", post(handlers::finance::generate_receipt))
        .route("/receipts", get(handlers::finance::list_receipts))
        .route("/reports", get(handlers::finance::get_financial_report))
        .route("/student-accounts", get(handlers::finance::list_student_accounts))
        .route("/student/:student_id/balance", get(handlers::finance::get_student_balance))
        .route("/student/:student_id/outstanding", get(handlers::finance::get_outstanding_invoices))
        .route("/refund", post(handlers::finance::process_refund))
        .route("/fee-waiver", post(handlers::finance::apply_fee_waiver))
        .route("/export", get(handlers::finance::export_financial_data))
}

/// Faculty routes
pub fn faculty_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::faculties::list_faculties))
        .route("/", post(handlers::faculties::create_faculty))
        .route("/:id", get(handlers::faculties::get_faculty))
        .route("/:id", put(handlers::faculties::update_faculty))
        .route("/:id", delete(handlers::faculties::delete_faculty))
        .route(
            "/:id/departments",
            get(handlers::faculties::get_departments),
        )
}

/// Department routes
pub fn department_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::departments::list_departments))
        .route("/", post(handlers::departments::create_department))
        .route("/:id", get(handlers::departments::get_department))
        .route("/:id", put(handlers::departments::update_department))
        .route("/:id", delete(handlers::departments::delete_department))
        .route("/:id/head", get(handlers::departments::get_head))
        .route("/:id/programs", get(handlers::departments::get_programs))
}

/// Program routes
pub fn program_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::programs::list_programs))
        .route("/", post(handlers::programs::create_program))
        .route("/:id", get(handlers::programs::get_program))
        .route("/:id", put(handlers::programs::update_program))
        .route("/:id", delete(handlers::programs::delete_program))
        .route("/:id/courses", get(handlers::programs::get_courses))
        .route("/:id/students", get(handlers::programs::get_students))
}

/// Academic Year routes
pub fn academic_year_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::academic_years::list_academic_years))
        .route("/", post(handlers::academic_years::create_academic_year))
        .route("/current", get(handlers::academic_years::get_current))
        .route("/:id", get(handlers::academic_years::get_academic_year))
        .route("/:id", put(handlers::academic_years::update_academic_year))
        .route(
            "/:id",
            delete(handlers::academic_years::delete_academic_year),
        )
        .route(
            "/:id/semesters",
            get(handlers::academic_years::get_semesters),
        )
}

/// Semester routes
pub fn semester_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::semesters::list_semesters))
        .route("/", post(handlers::semesters::create_semester))
        .route(
            "/current/:academic_year_id",
            get(handlers::semesters::get_current),
        )
        .route("/:id", get(handlers::semesters::get_semester))
        .route("/:id", put(handlers::semesters::update_semester))
        .route("/:id", delete(handlers::semesters::delete_semester))
}

/// Course routes
pub fn course_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::courses::list_courses))
        .route("/", post(handlers::courses::create_course))
        .route("/:id", get(handlers::courses::get_course))
        .route("/:id", put(handlers::courses::update_course))
        .route("/:id", delete(handlers::courses::delete_course))
        .route("/:id/publish", post(handlers::courses::publish_course))
        .route("/:id/archive", post(handlers::courses::archive_course))
        .route(
            "/:id/assign-lecturer",
            post(handlers::courses::assign_lecturer),
        )
        .route(
            "/:id/unassign-lecturer/:assignment_id",
            delete(handlers::courses::unassign_lecturer),
        )
        .route("/:id/assignments", get(handlers::courses::get_assignments))
        .route("/:id/enrollments", get(handlers::courses::get_enrollments))
}

/// Module routes
pub fn module_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::modules::create_module))
        .route("/:id", get(handlers::modules::get_module))
        .route("/:id", put(handlers::modules::update_module))
        .route("/:id", delete(handlers::modules::delete_module))
        .route("/:id/publish", post(handlers::modules::publish_module))
        .route(
            "/course/:course_id",
            get(handlers::modules::get_course_modules),
        )
        .route(
            "/reorder/:course_id",
            put(handlers::modules::reorder_modules),
        )
}

/// Lesson routes
pub fn lesson_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::lessons::create_lesson))
        .route("/:id", get(handlers::lessons::get_lesson))
        .route("/:id/content", get(handlers::lessons::get_lesson_content))
        .route("/:id", put(handlers::lessons::update_lesson))
        .route("/:id", delete(handlers::lessons::delete_lesson))
        .route("/:id/publish", post(handlers::lessons::publish_lesson))
        .route("/:id/complete", post(handlers::lessons::complete_lesson))
        .route(
            "/:id/progress/:student_id",
            get(handlers::lessons::get_student_progress),
        )
        .route(
            "/module/:module_id",
            get(handlers::lessons::get_module_lessons),
        )
        .route(
            "/reorder/:module_id",
            put(handlers::lessons::reorder_lessons),
        )
}

/// Material routes
pub fn material_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::materials::create_material))
        .route("/:id", get(handlers::materials::get_material))
        .route("/:id", put(handlers::materials::update_material))
        .route("/:id", delete(handlers::materials::delete_material))
        .route(
            "/lesson/:lesson_id",
            get(handlers::materials::get_lesson_materials),
        )
        .route(
            "/course/:course_id",
            get(handlers::materials::get_course_materials),
        )
}

/// Announcement routes
pub fn announcement_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::announcements::create_announcement))
        .route("/:id", get(handlers::announcements::get_announcement))
        .route("/:id", put(handlers::announcements::update_announcement))
        .route("/:id", delete(handlers::announcements::delete_announcement))
        .route(
            "/:id/publish",
            post(handlers::announcements::publish_announcement),
        )
        .route(
            "/course/:course_id",
            get(handlers::announcements::get_course_announcements),
        )
}

/// Assignment routes
pub fn assignment_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::assignments::list_assignments))
        .route("/", post(handlers::assignments::create_assignment))
        .route("/:id", get(handlers::assignments::get_assignment))
        .route("/:id", put(handlers::assignments::update_assignment))
        .route("/:id", delete(handlers::assignments::delete_assignment))
        .route(
            "/:id/publish",
            post(handlers::assignments::publish_assignment),
        )
        .route("/:id/close", post(handlers::assignments::close_assignment))
        .route(
            "/:id/attachments",
            post(handlers::assignments::add_attachment),
        )
        .route(
            "/:id/attachments/:attachment_id",
            delete(handlers::assignments::remove_attachment),
        )
        .route(
            "/:id/submit",
            post(handlers::assignments::submit_assignment),
        )
        .route(
            "/:id/submissions",
            get(handlers::assignments::get_submissions),
        )
        .route(
            "/:id/submissions/:submission_id",
            get(handlers::assignments::get_submission),
        )
        .route(
            "/:id/submissions/:submission_id/grade",
            put(handlers::assignments::grade_submission),
        )
        .route(
            "/:id/publish-grades",
            post(handlers::assignments::publish_grades),
        )
        .route(
            "/:id/extend-deadline",
            post(handlers::assignments::extend_deadline),
        )
        .route(
            "/:id/status/:student_id",
            get(handlers::assignments::get_student_status),
        )
        .route(
            "/:id/discussions",
            get(handlers::assignments::list_assignment_discussions),
        )
        // Student routes
        .route("/student/list", get(handlers::assignments::list_student_assignments))
    }
}

/// Examination routes
pub fn examination_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::examinations::list_examinations))
        .route("/", post(handlers::examinations::create_examination))
        .route("/:id", get(handlers::examinations::get_examination))
        .route("/:id", put(handlers::examinations::update_examination))
        .route("/:id", delete(handlers::examinations::delete_examination))
        .route(
            "/:id/publish",
            post(handlers::examinations::publish_examination),
        )
        .route(
            "/:id/cancel",
            post(handlers::examinations::cancel_examination),
        )
        .route("/:id/questions", post(handlers::examinations::add_question))
        .route(
            "/:id/questions/:question_id",
            put(handlers::examinations::update_question),
        )
        .route(
            "/:id/questions/:question_id",
            delete(handlers::examinations::delete_question),
        )
        .route(
            "/:id/questions/reorder",
            put(handlers::examinations::reorder_questions),
        )
        .route("/:id/start", post(handlers::examinations::start_attempt))
        .route("/:id/submit", post(handlers::examinations::submit_attempt))
        .route(
            "/attempts/:attempt_id",
            get(handlers::examinations::get_attempt),
        )
        .route(
            "/attempts/:attempt_id/answer",
            put(handlers::examinations::save_answer),
        )
        .route(
            "/attempts/:attempt_id/auto-submit",
            post(handlers::examinations::auto_submit),
        )
        .route("/:id/attempts", get(handlers::examinations::get_attempts))
        .route(
            "/:id/grade/:attempt_id",
            put(handlers::examinations::grade_attempt),
        )
        .route(
            "/:id/publish-results",
            post(handlers::examinations::publish_results),
        )
        .route(
            "/:id/statistics",
            get(handlers::examinations::get_statistics),
        )
        .route(
            "/:id/extend-time/:attempt_id",
            put(handlers::examinations::extend_time),
        )
        .route(
            "/:id/availability/:student_id",
            get(handlers::examinations::get_availability),
        )
}

/// Quiz routes
pub fn quiz_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::quizzes::list_quizzes))
        .route("/", post(handlers::quizzes::create_quiz))
        .route("/:id", get(handlers::quizzes::get_quiz))
        .route("/:id", put(handlers::quizzes::update_quiz))
        .route("/:id", delete(handlers::quizzes::delete_quiz))
        .route("/:id/publish", post(handlers::quizzes::publish_quiz))
        .route("/:id/close", post(handlers::quizzes::close_quiz))
        .route("/:id/questions", post(handlers::quizzes::add_question))
        .route(
            "/:id/questions/:question_id",
            put(handlers::quizzes::update_question),
        )
        .route(
            "/:id/questions/:question_id",
            delete(handlers::quizzes::delete_question),
        )
        .route(
            "/:id/questions/reorder",
            put(handlers::quizzes::reorder_questions),
        )
        .route("/:id/start", post(handlers::quizzes::start_attempt))
        .route("/:id/submit", post(handlers::quizzes::submit_attempt))
        .route("/attempts/:attempt_id", get(handlers::quizzes::get_attempt))
        .route(
            "/attempts/:attempt_id/answer",
            put(handlers::quizzes::save_answer),
        )
        .route("/:id/attempts", get(handlers::quizzes::get_attempts))
        .route(
            "/:id/grade/:attempt_id",
            put(handlers::quizzes::grade_attempt),
        )
        .route(
            "/:id/publish-results",
            post(handlers::quizzes::publish_results),
        )
}

/// Question Bank routes
pub fn question_bank_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::question_bank::list_questions))
        .route("/", post(handlers::question_bank::create_question))
        .route("/:id", get(handlers::question_bank::get_question))
        .route("/:id", put(handlers::question_bank::update_question))
        .route("/:id", delete(handlers::question_bank::delete_question))
        .route(
            "/import/:examination_id",
            post(handlers::question_bank::import_questions),
        )
        .route(
            "/export/:examination_id",
            get(handlers::question_bank::export_questions),
        )
}

/// Question Management routes (standalone questions and question banks)
pub fn question_management_routes() -> Router<AppState> {
    Router::new()
        // Question CRUD
        .route("/questions", get(handlers::question_bank_management::list_questions))
        .route(
            "/questions",
            post(handlers::question_bank_management::create_question),
        )
        .route(
            "/questions/:id",
            get(handlers::question_bank_management::get_question),
        )
        .route(
            "/questions/:id",
            put(handlers::question_bank_management::update_question),
        )
        .route(
            "/questions/:id",
            delete(handlers::question_bank_management::delete_question),
        )
        // Question Bank CRUD
        .route(
            "/question-banks",
            get(handlers::question_bank_management::list_question_banks),
        )
        .route(
            "/question-banks",
            post(handlers::question_bank_management::create_question_bank),
        )
        .route(
            "/question-banks/:id",
            get(handlers::question_bank_management::get_question_bank),
        )
        .route(
            "/question-banks/:id",
            put(handlers::question_bank_management::update_question_bank),
        )
        .route(
            "/question-banks/:id",
            delete(handlers::question_bank_management::delete_question_bank),
        )
        // Questions in Bank
        .route(
            "/question-banks/:bank_id/questions",
            get(handlers::question_bank_management::list_questions_in_bank),
        )
        .route(
            "/question-banks/:bank_id/questions",
            post(handlers::question_bank_management::add_question_to_bank),
        )
        .route(
            "/question-banks/:bank_id/questions/:question_id",
            delete(handlers::question_bank_management::remove_question_from_bank),
        )
        // Add to Library
        .route(
            "/questions/:id/add-to-library",
            post(handlers::question_bank_management::add_question_to_library),
        )
}

/// Deadline routes
pub fn deadline_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::deadlines::list_deadlines))
        .route("/", post(handlers::deadlines::create_deadline))
        .route("/:id", get(handlers::deadlines::get_deadline))
        .route("/:id", put(handlers::deadlines::update_deadline))
        .route("/:id", delete(handlers::deadlines::delete_deadline))
        .route(
            "/upcoming/:student_id",
            get(handlers::deadlines::get_upcoming),
        )
        .route(
            "/course/:course_id",
            get(handlers::deadlines::get_course_deadlines),
        )
        .route("/:id/extend", post(handlers::deadlines::request_extension))
        .route(
            "/extensions/:extension_id/approve",
            put(handlers::deadlines::approve_extension),
        )
        .route(
            "/extensions/:extension_id/reject",
            put(handlers::deadlines::reject_extension),
        )
        .route(
            "/extensions/pending",
            get(handlers::deadlines::get_pending_extensions),
        )
}

/// Calendar routes
pub fn calendar_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/student/:student_id",
            get(handlers::calendar::get_student_calendar),
        )
        .route(
            "/lecturer/:lecturer_id",
            get(handlers::calendar::get_lecturer_calendar),
        )
        .route(
            "/course/:course_id",
            get(handlers::calendar::get_course_calendar),
        )
        .route("/events", post(handlers::calendar::add_event))
        .route("/events/:id", put(handlers::calendar::update_event))
        .route("/events/:id", delete(handlers::calendar::delete_event))
}

/// Grade routes
pub fn grade_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/course/:course_id/calculate",
            post(handlers::grades::calculate_course_grade),
        )
        .route(
            "/course/:course_id/publish",
            post(handlers::grades::publish_grades),
        )
        .route(
            "/course/:course_id/approve",
            post(handlers::grades::approve_results),
        )
        .route(
            "/course/:course_id/reject",
            post(handlers::grades::reject_results),
        )
        .route(
            "/student/:student_id",
            get(handlers::grades::get_student_grades),
        )
        .route(
            "/course/:course_id",
            get(handlers::grades::get_course_grades),
        )
        .route(
            "/student/:student_id/transcript",
            get(handlers::grades::generate_transcript),
        )
        .route(
            "/enrollment/:enrollment_id",
            put(handlers::grades::update_grade),
        )
        .route(
            "/course/:course_id/distribution",
            get(handlers::grades::get_distribution),
        )
        .route(
            "/course/:course_id/statistics",
            get(handlers::grades::get_statistics),
        )
        .route(
            "/course/:course_id/export",
            get(handlers::grades::export_grades),
        )
        .route(
            "/course/:course_id/import",
            post(handlers::grades::import_grades),
        )
        .route(
            "/course/:course_id/validate",
            get(handlers::grades::validate_scheme),
        )
}

/// Attendance routes
pub fn attendance_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::attendance::record_attendance))
        .route("/bulk", post(handlers::attendance::bulk_record_attendance))
        .route("/:id", get(handlers::attendance::get_attendance))
        .route("/:id", put(handlers::attendance::update_attendance))
        .route("/:id", delete(handlers::attendance::delete_attendance))
        .route("/", get(handlers::attendance::list_attendance))
        .route(
            "/student/:student_id/course/:course_id",
            get(handlers::attendance::get_student_attendance),
        )
        .route(
            "/course/:course_id/date/:date",
            get(handlers::attendance::get_course_attendance),
        )
        .route(
            "/student/:student_id/course/:course_id/summary",
            get(handlers::attendance::get_student_summary),
        )
        .route(
            "/course/:course_id/summary",
            get(handlers::attendance::get_course_summary),
        )
        .route(
            "/course/:course_id/low-attendance",
            get(handlers::attendance::get_low_attendance),
        )
        .route(
            "/course/:course_id/report",
            get(handlers::attendance::generate_report),
        )
}

/// Finance routes
pub fn finance_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/fee-structures",
            get(handlers::finance::list_fee_structures),
        )
        .route(
            "/fee-structures",
            post(handlers::finance::create_fee_structure),
        )
        .route(
            "/fee-structures/:id",
            get(handlers::finance::get_fee_structure),
        )
        .route(
            "/fee-structures/:id",
            put(handlers::finance::update_fee_structure),
        )
        .route(
            "/fee-structures/:id",
            delete(handlers::finance::delete_fee_structure),
        )
        .route(
            "/invoices/generate",
            post(handlers::finance::generate_invoices),
        )
        .route("/invoices", get(handlers::finance::list_invoices))
        .route("/invoices/:id", get(handlers::finance::get_invoice))
        .route("/payments", post(handlers::finance::record_payment))
        .route("/payments", get(handlers::finance::list_payments))
        .route("/payments/:id", get(handlers::finance::get_payment))
        .route(
            "/student/:student_id/account",
            get(handlers::finance::get_student_account),
        )
        .route(
            "/student/:student_id/balance",
            get(handlers::finance::get_student_balance),
        )
        .route(
            "/student/:student_id/outstanding",
            get(handlers::finance::get_outstanding_invoices),
        )
        .route(
            "/payments/:payment_id/receipt",
            post(handlers::finance::generate_receipt),
        )
        .route("/receipts/:id", get(handlers::finance::get_receipt))
        .route("/fee-waiver", post(handlers::finance::apply_fee_waiver))
        .route("/reports", get(handlers::finance::get_financial_report))
        .route("/export", get(handlers::finance::export_financial_data))
        .route("/refund", post(handlers::finance::process_refund))
}

/// Notification routes
pub fn notification_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::notifications::list_notifications))
        .route("/", post(handlers::notifications::create_notification))
        .route("/bulk", post(handlers::notifications::bulk_create))
        .route("/:id", get(handlers::notifications::get_notification))
        .route("/:id/read", put(handlers::notifications::mark_as_read))
        .route("/read-all", put(handlers::notifications::mark_all_as_read))
        .route("/:id", delete(handlers::notifications::delete_notification))
        .route(
            "/unread-count/:user_id",
            get(handlers::notifications::get_unread_count),
        )
        .route(
            "/send-deadline-reminders",
            post(handlers::notifications::send_deadline_reminders),
        )
        .route(
            "/send-exam-reminders",
            post(handlers::notifications::send_exam_reminders),
        )
        .route(
            "/send-grade-notifications/:course_id",
            post(handlers::notifications::send_grade_notifications),
        )
        .route(
            "/send-announcement/:announcement_id",
            post(handlers::notifications::send_announcement_notification),
        )
        .route("/send-custom", post(handlers::notifications::send_custom))
}

/// File routes
pub fn file_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(handlers::files::upload_file))
        .route("/multiple", post(handlers::files::upload_multiple))
        .route("/:id", get(handlers::files::get_file))
        .route("/:id", delete(handlers::files::delete_file))
        .route("/:id/download", get(handlers::files::get_download_url))
        .route("/:id/upload-url", get(handlers::files::get_upload_url))
        .route("/", get(handlers::files::list_files))
        .route("/stats", get(handlers::files::get_usage_stats))
        .route("/:id/verify", get(handlers::files::verify_integrity))
        .route("/:id/move", put(handlers::files::move_file))
        .route("/:id/copy", post(handlers::files::copy_file))
}

/// Discussion routes
pub fn discussion_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handlers::discussion::list_threads))
        .route("/", post(handlers::discussion::create_thread))
        .route("/:id", get(handlers::discussion::get_thread))
        .route("/:id", put(handlers::discussion::update_thread))
        .route("/:id", delete(handlers::discussion::delete_thread))
        .route("/:id/pin", post(handlers::discussion::pin_thread))
        .route("/:id/unpin", post(handlers::discussion::unpin_thread))
        .route("/:id/lock", post(handlers::discussion::lock_thread))
        .route("/:id/unlock", post(handlers::discussion::unlock_thread))
        .route("/:id/resolve", post(handlers::discussion::resolve_thread))
        .route(
            "/course/:course_id",
            get(handlers::discussion::get_course_threads),
        )
        .route("/:id/posts", get(handlers::discussion::get_thread_posts))
        .route("/:id/posts", post(handlers::discussion::create_post))
        .route("/posts/:id", put(handlers::discussion::update_post))
        .route("/posts/:id", delete(handlers::discussion::delete_post))
        .route(
            "/posts/:id/solution",
            post(handlers::discussion::mark_solution),
        )
        .route(
            "/posts/:id/react",
            post(handlers::discussion::react_to_post),
        )
        .route(
            "/posts/:id/react",
            delete(handlers::discussion::remove_reaction),
        )
        .route(
            "/posts/:id/reactions",
            get(handlers::discussion::get_post_reactions),
        )
        .route("/search/threads", get(handlers::discussion::search_threads))
        .route("/search/posts", get(handlers::discussion::search_posts))
        .route(
            "/:id/subscribe",
            post(handlers::discussion::subscribe_thread),
        )
        .route(
            "/:id/unsubscribe",
            post(handlers::discussion::unsubscribe_thread),
        )
        .route(
            "/:id/subscribers",
            get(handlers::discussion::get_thread_subscribers),
        )
}

/// Group Management routes (groups, members, discussions, late penalties, settings)
pub fn group_management_routes() -> Router<AppState> {
    Router::new()
        // Group CRUD
        .route("/groups", get(handlers::group_discussion_management::list_groups))
        .route(
            "/groups",
            post(handlers::group_discussion_management::create_group),
        )
        .route(
            "/groups/:id",
            get(handlers::group_discussion_management::get_group),
        )
        .route(
            "/groups/:id",
            put(handlers::group_discussion_management::update_group),
        )
        .route(
            "/groups/:id",
            delete(handlers::group_discussion_management::delete_group),
        )
        // Group Members
        .route(
            "/groups/:group_id/members",
            get(handlers::group_discussion_management::list_group_members),
        )
        .route(
            "/groups/:group_id/members",
            post(handlers::group_discussion_management::add_group_member),
        )
        .route(
            "/groups/:group_id/members/:student_id",
            delete(handlers::group_discussion_management::remove_group_member),
        )
        // Group Discussions
        .route(
            "/groups/:group_id/discussions",
            get(handlers::group_discussion_management::list_group_discussions),
        )
        .route(
            "/groups/:group_id/discussions",
            post(handlers::group_discussion_management::create_group_discussion),
        )
        .route(
            "/groups/:group_id/discussions/:id",
            get(handlers::group_discussion_management::get_group_discussion),
        )
        .route(
            "/groups/:group_id/discussions/:id",
            put(handlers::group_discussion_management::update_group_discussion),
        )
        .route(
            "/groups/:group_id/discussions/:id",
            delete(handlers::group_discussion_management::delete_group_discussion),
        )
        // Discussion Posts
        .route(
            "/discussions/:discussion_id/posts",
            get(handlers::group_discussion_management::list_discussion_posts),
        )
        .route(
            "/discussions/:discussion_id/posts",
            post(handlers::group_discussion_management::create_discussion_post),
        )
        .route(
            "/discussions/:discussion_id/posts/:post_id",
            put(handlers::group_discussion_management::update_discussion_post),
        )
        .route(
            "/discussions/:discussion_id/posts/:post_id",
            delete(handlers::group_discussion_management::delete_discussion_post),
        )
        // Late Penalties
        .route(
            "/courses/:course_id/late-penalties",
            get(handlers::group_discussion_management::list_late_penalties),
        )
        .route(
            "/courses/:course_id/late-penalties",
            post(handlers::group_discussion_management::create_late_penalty),
        )
        .route(
            "/courses/:course_id/late-penalties/:id",
            get(handlers::group_discussion_management::get_late_penalty),
        )
        // Discussion Settings
        .route(
            "/courses/:course_id/discussion-settings",
            get(handlers::group_discussion_management::list_discussion_settings),
        )
        .route(
            "/courses/:course_id/discussion-settings",
            post(handlers::group_discussion_management::create_discussion_settings),
        )
        .route(
            "/courses/:course_id/discussion-settings/:id",
            put(handlers::group_discussion_management::update_discussion_settings),
        )
}

/// Certificate Management routes
pub fn certificate_routes() -> Router<AppState> {
    Router::new()
        .route("/certificates", get(handlers::certificate::list_certificates))
        .route(
            "/certificates",
            post(handlers::certificate::create_certificate),
        )
        .route(
            "/certificates/:id",
            get(handlers::certificate::get_certificate),
        )
        .route(
            "/certificates/:id/revoke",
            post(handlers::certificate::revoke_certificate),
        )
        .route(
            "/certificates/:id/reinstate",
            post(handlers::certificate::reinstate_certificate),
        )
        .route(
            "/certificates/student/:student_id",
            get(handlers::certificate::list_student_certificates),
        )
        .route(
            "/certificates/course/:course_id",
            get(handlers::certificate::list_course_certificates),
        )
        .route(
            "/certificates/number/:number",
            get(handlers::certificate::get_certificate_by_number),
        )
        .route(
            "/certificates/expire",
            post(handlers::certificate::expire_expired_certificates),
        )
}

/// Blog Management routes
pub fn blog_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/blogs",
            get(handlers::blog::list_blog_posts),
        )
        .route(
            "/blogs",
            post(handlers::blog::create_blog_post),
        )
        .route(
            "/blogs/:id",
            get(handlers::blog::get_blog_post),
        )
        .route(
            "/blogs/:id",
            put(handlers::blog::update_blog_post),
        )
        .route(
            "/blogs/:id",
            delete(handlers::blog::delete_blog_post),
        )
        .route(
            "/blogs/:id/publish",
            post(handlers::blog::publish_blog_post),
        )
        .route(
            "/blogs/:id/archive",
            post(handlers::blog::archive_blog_post),
        )
        .route(
            "/blogs/slug/:slug",
            get(handlers::blog::get_blog_post_by_slug),
        )
}
