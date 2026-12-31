//! Instructor Assignment Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::common::{Pagination as CommonPagination, PaginatedResult};
use application::services::assignment::{
    AssignmentService, CreateAssignmentCommand, CreateAssignmentQuestionCommand,
    UpdateAssignmentCommand, UpdateAssignmentQuestionCommand,
    AssignmentQuestion, Assignment as ServiceAssignment,
};
use axum::{extract::State, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::common::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct InstructorAssignment {
    pub id: String,
    pub course_id: String,
    pub title: String,
    pub description: String,
    pub instructions: Option<String>,
    pub max_score: i32,
    pub weight: i32,
    pub release_date: String,
    pub due_date: String,
    pub late_deadline: Option<String>,
    pub grace_period_minutes: i32,
    pub late_penalty_per_day: f64,
    pub allowed_file_types: Vec<String>,
    pub max_file_size_mb: i32,
    pub max_submission_attempts: i32,
    pub allow_resubmission: bool,
    pub resubmission_deadline: Option<String>,
    pub plagiarism_check: bool,
    pub grade_publish_date: Option<String>,
    pub is_group_assignment: bool,
    pub max_group_size: i32,
    pub auto_open_date: Option<String>,
    pub auto_close_date: Option<String>,
    pub is_scheduled: bool,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub questions: Vec<InstructorAssignmentQuestion>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InstructorAssignmentQuestion {
    pub id: String,
    pub assignment_id: String,
    pub question_text: String,
    pub question_type: String,
    pub options: Option<Vec<String>>,
    pub correct_answer: Option<String>,
    pub points: i32,
    pub order_index: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct InstructorAssignmentCreate {
    pub course_id: String,
    pub title: String,
    pub description: String,
    pub instructions: Option<String>,
    pub max_score: i32,
    pub weight: i32,
    pub release_date: String,
    pub due_date: String,
    pub late_deadline: Option<String>,
    pub grace_period_minutes: i32,
    pub late_penalty_per_day: f64,
    pub allowed_file_types: Vec<String>,
    pub max_file_size_mb: i32,
    pub max_submission_attempts: i32,
    pub allow_resubmission: bool,
    pub resubmission_deadline: Option<String>,
    pub plagiarism_check: bool,
    pub grade_publish_date: Option<String>,
    pub is_group_assignment: bool,
    pub max_group_size: i32,
    pub auto_open_date: Option<String>,
    pub auto_close_date: Option<String>,
    pub is_scheduled: bool,
    pub questions: Vec<InstructorAssignmentQuestionCreate>,
}

#[derive(Debug, Deserialize)]
pub struct InstructorAssignmentQuestionCreate {
    pub question_text: String,
    pub question_type: String,
    pub options: Option<Vec<String>>,
    pub correct_answer: Option<String>,
    pub points: i32,
    pub order_index: i32,
}

#[derive(Debug, Deserialize)]
pub struct InstructorAssignmentUpdate {
    pub title: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub max_score: Option<i32>,
    pub weight: Option<i32>,
    pub release_date: Option<String>,
    pub due_date: Option<String>,
    pub late_deadline: Option<String>,
    pub grace_period_minutes: Option<i32>,
    pub late_penalty_per_day: Option<f64>,
    pub allowed_file_types: Option<Vec<String>>,
    pub max_file_size_mb: Option<i32>,
    pub max_submission_attempts: Option<i32>,
    pub allow_resubmission: Option<bool>,
    pub resubmission_deadline: Option<String>,
    pub plagiarism_check: Option<bool>,
    pub grade_publish_date: Option<String>,
    pub status: Option<String>,
    pub auto_open_date: Option<String>,
    pub auto_close_date: Option<String>,
    pub is_scheduled: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
pub struct InstructorAssignmentListParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub course_id: Option<String>,
    pub status: Option<String>,
}

/// List instructor's assignments
pub async fn list_assignments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorAssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorAssignment>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    // TODO: Implement actual database query with filters
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        pagination,
    ))))
}

/// Get instructor's assignment
pub async fn get_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(assignment_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<InstructorAssignment>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    // TODO: Implement actual database query
    Err(ApiError::NotFound("Assignment not found".into()))
}

/// Create instructor assignment
pub async fn create_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<InstructorAssignmentCreate>,
) -> ApiResult<(StatusCode, Json<ApiResponse<InstructorAssignment>>)> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let service_cmd = CreateAssignmentCommand {
        course_id: cmd.course_id.into(),
        lecturer_id: auth_user.id,
        title: cmd.title,
        description: cmd.description,
        instructions: cmd.instructions,
        max_score: cmd.max_score as u16,
        weight: cmd.weight.into(),
        release_date: cmd.release_date.parse().map_err(|_| ApiError::BadRequest("Invalid release date".into()))?,
        due_date: cmd.due_date.parse().map_err(|_| ApiError::BadRequest("Invalid due date".into()))?,
        late_deadline: cmd.late_deadline.and_then(|s| s.parse().ok()),
        grace_period_minutes: cmd.grace_period_minutes as u32,
        late_penalty_per_day: cmd.late_penalty_per_day.into(),
        allowed_file_types: cmd.allowed_file_types,
        max_file_size_mb: cmd.max_file_size_mb as u32,
        max_submission_attempts: cmd.max_submission_attempts as u8,
        allow_resubmission: cmd.allow_resubmission,
        resubmission_deadline: cmd.resubmission_deadline.and_then(|s| s.parse().ok()),
        plagiarism_check: cmd.plagiarism_check,
        grade_publish_date: cmd.grade_publish_date.and_then(|s| s.parse().ok()),
        is_group_assignment: cmd.is_group_assignment,
        max_group_size: cmd.max_group_size as u8,
        auto_open_date: cmd.auto_open_date.and_then(|s| s.parse().ok()),
        auto_close_date: cmd.auto_close_date.and_then(|s| s.parse().ok()),
        is_scheduled: cmd.is_scheduled,
    };

    let assignment = state.assignment_service.create_assignment(service_cmd).await?;

    // Create questions if provided
    for q in cmd.questions {
        let question_cmd = CreateAssignmentQuestionCommand {
            assignment_id: assignment.id,
            question_text: q.question_text,
            question_type: q.question_type,
            options: q.options.map(serde_json::Value::Array),
            correct_answer: q.correct_answer,
            points: q.points,
            order_index: q.order_index,
        };
        let _ = state.assignment_service.add_question(question_cmd).await;
    }

    let response = InstructorAssignment {
        id: assignment.id.to_string(),
        course_id: assignment.course_id.to_string(),
        title: assignment.title,
        description: assignment.description.unwrap_or_default(),
        instructions: assignment.instructions,
        max_score: assignment.max_score as i32,
        weight: assignment.weight as i32,
        release_date: assignment.release_date.to_rfc3339(),
        due_date: assignment.due_date.to_rfc3339(),
        late_deadline: assignment.late_deadline.map(|d| d.to_rfc3339()),
        grace_period_minutes: assignment.grace_period_minutes as i32,
        late_penalty_per_day: assignment.late_penalty_per_day as f64,
        allowed_file_types: assignment.allowed_file_types,
        max_file_size_mb: assignment.max_file_size_mb as i32,
        max_submission_attempts: assignment.max_submission_attempts as i32,
        allow_resubmission: assignment.allow_resubmission,
        resubmission_deadline: assignment.resubmission_deadline.map(|d| d.to_rfc3339()),
        plagiarism_check: assignment.plagiarism_check,
        grade_publish_date: assignment.grade_publish_date.map(|d| d.to_rfc3339()),
        is_group_assignment: assignment.is_group_assignment,
        max_group_size: assignment.max_group_size as i32,
        auto_open_date: assignment.auto_open_date.map(|d| d.to_rfc3339()),
        auto_close_date: assignment.auto_close_date.map(|d| d.to_rfc3339()),
        is_scheduled: assignment.is_scheduled,
        status: assignment.status,
        created_at: assignment.created_at.to_rfc3339(),
        updated_at: assignment.updated_at.to_rfc3339(),
        questions: vec![],
    };

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::success(response)),
    ))
}

/// Update instructor assignment
pub async fn update_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(assignment_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<InstructorAssignmentUpdate>,
) -> ApiResult<Json<ApiResponse<InstructorAssignment>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let mut service_cmd = UpdateAssignmentCommand::default();
    
    if let Some(title) = cmd.title { service_cmd.title = Some(title); }
    if let Some(description) = cmd.description { service_cmd.description = Some(description); }
    if let Some(instructions) = cmd.instructions { service_cmd.instructions = Some(instructions); }
    if let Some(max_score) = cmd.max_score { service_cmd.max_score = Some(max_score as u16); }
    if let Some(weight) = cmd.weight { service_cmd.weight = Some(weight.into()); }
    if let Some(release_date) = cmd.release_date { service_cmd.release_date = Some(release_date.parse().map_err(|_| ApiError::BadRequest("Invalid release date".into()))?); }
    if let Some(due_date) = cmd.due_date { service_cmd.due_date = Some(due_date.parse().map_err(|_| ApiError::BadRequest("Invalid due date".into()))?); }
    if let Some(auto_open) = cmd.auto_open_date { service_cmd.auto_open_date = Some(auto_open.parse().map_err(|_| ApiError::BadRequest("Invalid auto open date".into()))?); }
    if let Some(auto_close) = cmd.auto_close_date { service_cmd.auto_close_date = Some(auto_close.parse().map_err(|_| ApiError::BadRequest("Invalid auto close date".into()))?); }
    if let Some(is_scheduled) = cmd.is_scheduled { service_cmd.is_scheduled = Some(is_scheduled); }
    if let Some(status) = cmd.status { service_cmd.status = Some(status); }
    
    // Add other fields as needed

    let assignment = state.assignment_service.update_assignment(assignment_id.into(), service_cmd).await?;
    
    let response = InstructorAssignment {
        id: assignment.id.to_string(),
        course_id: assignment.course_id.to_string(),
        title: assignment.title,
        description: assignment.description.unwrap_or_default(),
        instructions: assignment.instructions,
        max_score: assignment.max_score as i32,
        weight: assignment.weight as i32,
        release_date: assignment.release_date.to_rfc3339(),
        due_date: assignment.due_date.to_rfc3339(),
        late_deadline: assignment.late_deadline.map(|d| d.to_rfc3339()),
        grace_period_minutes: assignment.grace_period_minutes as i32,
        late_penalty_per_day: assignment.late_penalty_per_day as f64,
        allowed_file_types: assignment.allowed_file_types,
        max_file_size_mb: assignment.max_file_size_mb as i32,
        max_submission_attempts: assignment.max_submission_attempts as i32,
        allow_resubmission: assignment.allow_resubmission,
        resubmission_deadline: assignment.resubmission_deadline.map(|d| d.to_rfc3339()),
        plagiarism_check: assignment.plagiarism_check,
        grade_publish_date: assignment.grade_publish_date.map(|d| d.to_rfc3339()),
        is_group_assignment: assignment.is_group_assignment,
        max_group_size: assignment.max_group_size as i32,
        auto_open_date: assignment.auto_open_date.map(|d| d.to_rfc3339()),
        auto_close_date: assignment.auto_close_date.map(|d| d.to_rfc3339()),
        is_scheduled: assignment.is_scheduled,
        status: assignment.status,
        created_at: assignment.created_at.to_rfc3339(),
        updated_at: assignment.updated_at.to_rfc3339(),
        questions: vec![],
    };

    Ok(Json(ApiResponse::success(response)))
}

/// Delete instructor assignment
pub async fn delete_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(assignment_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.assignment_service.delete_assignment(assignment_id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// List instructor's assignments
pub async fn list_assignments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<InstructorAssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<InstructorAssignment>>>> {
    if !state.has_permission(&[auth_user.role], Permission::InstructorCommunicationRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let pagination = CommonPagination {
        page: params.page.unwrap_or(1),
        per_page: params.per_page.unwrap_or(20),
    };

    // TODO: Implement actual database query with filters
    Ok(Json(ApiResponse::success(PaginatedResult::new(
        vec![],
        0,
        pagination,
    ))))
}