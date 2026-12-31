//! API Request Handlers

pub mod academic_years;
pub mod announcements;
pub mod assignments;
pub mod attendance;
pub mod auth;
pub mod calendar;
pub mod courses;
pub mod deadlines;
pub mod departments;
pub mod discussion;
pub mod enrollment_applications;
pub mod examinations;
pub mod faculties;
pub mod files;
pub mod finance;
pub mod grades;
pub mod group_discussion_management;
pub mod instructor_assignment;
pub mod instructor_blog;
pub mod instructor_communication;
pub mod lecturers;
pub mod certificate;
pub mod blog;
pub mod lessons;
pub mod materials;
pub mod modules;
pub mod notifications;
pub mod programs;
pub mod question_bank;
pub mod question_bank_management;
pub mod quizzes;
pub mod semesters;
pub mod students;
pub mod users;
pub mod worker;

use api_common::{
    errors::ApiResult,
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::*;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;

// Re-export all handler modules
pub use academic_years::*;
pub use announcements::*;
pub use assignments::*;
pub use attendance::*;
pub use auth::*;
pub use calendar::*;
pub use courses::*;
pub use deadlines::*;
pub use departments::*;
pub use enrollment_applications::*;
pub use discussion::*;
pub use examinations::*;
pub use faculties::*;
pub use files::*;
pub use finance::*;
pub use grades::*;
pub use instructor_assignment::*;
pub use instructor_blog::*;
pub use instructor_communication::*;
pub use lecturers::*;
pub use lessons::*;
pub use materials::*;
pub use modules::*;
pub use notifications::*;
pub use programs::*;
pub use question_bank::*;
pub use quizzes::*;
pub use semesters::*;
pub use students::*;
pub use users::*;
pub use worker::*;

/// Common handler response wrapper
pub fn success<T>(data: T) -> ApiResult<Json<ApiResponse<T>>> {
    Ok(Json(ApiResponse::success(data)))
}

pub fn created<T>(data: T) -> ApiResult<(StatusCode, Json<ApiResponse<T>>)> {
    Ok((StatusCode::CREATED, Json(ApiResponse::success(data))))
}

pub fn no_content() -> ApiResult<StatusCode> {
    Ok(StatusCode::NO_CONTENT)
}
