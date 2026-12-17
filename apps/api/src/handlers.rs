//! API Request Handlers

pub mod auth;
pub mod users;
pub mod students;
pub mod lecturers;
pub mod faculties;
pub mod departments;
pub mod programs;
pub mod academic_years;
pub mod semesters;
pub mod courses;
pub mod modules;
pub mod lessons;
pub mod materials;
pub mod announcements;
pub mod assignments;
pub mod examinations;
pub mod quizzes;
pub mod question_bank;
pub mod deadlines;
pub mod calendar;
pub mod grades;
pub mod attendance;
pub mod finance;
pub mod notifications;
pub mod files;
pub mod discussion;

use api_common::{
    errors::ApiResult,
    extractors::{AuthUser, ValidatedJson, ValidatedQuery, ValidatedPath},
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
pub use auth::*;
pub use users::*;
pub use students::*;
pub use lecturers::*;
pub use faculties::*;
pub use departments::*;
pub use programs::*;
pub use academic_years::*;
pub use semesters::*;
pub use courses::*;
pub use modules::*;
pub use lessons::*;
pub use materials::*;
pub use announcements::*;
pub use assignments::*;
pub use examinations::*;
pub use quizzes::*;
pub use question_bank::*;
pub use deadlines::*;
pub use calendar::*;
pub use grades::*;
pub use attendance::*;
pub use finance::*;
pub use notifications::*;
pub use files::*;
pub use discussion::*;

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