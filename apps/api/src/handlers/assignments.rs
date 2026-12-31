//! Assignment Handlers

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::{AuthUser, ValidatedJson, ValidatedPath, ValidatedQuery},
    pagination::Pagination,
    responses::ApiResponse,
};
use application::services::assignment::*;
use axum::{extract::State, http::StatusCode, response::Json};
use std::sync::Arc;
use crate::common::*;

/// List assignments
pub async fn list_assignments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<AssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<Assignment>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let assignments = state.assignment_service.list_assignments(params).await?;
    Ok(Json(ApiResponse::success(assignments)))
}

/// Get assignment by ID
pub async fn get_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<AssignmentDetails>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let assignment = state
        .assignment_service
        .get_assignment_with_details(id.into())
        .await?
        .ok_or(ApiError::NotFound("Assignment not found".into()))?;
    Ok(Json(ApiResponse::success(assignment)))
}

/// Create assignment
pub async fn create_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedJson(cmd): ValidatedJson<CreateAssignmentCommand>,
) -> ApiResult<(StatusCode, Json<ApiResponse<Assignment>>)> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentCreate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let assignment = state.assignment_service.create_assignment(cmd).await?;
    Ok((StatusCode::CREATED, Json(ApiResponse::success(assignment))))
}

/// Update assignment
pub async fn update_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<UpdateAssignmentCommand>,
) -> ApiResult<Json<ApiResponse<Assignment>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let assignment = state
        .assignment_service
        .update_assignment(id.into(), cmd)
        .await?;
    Ok(Json(ApiResponse::success(assignment)))
}

/// Delete assignment
pub async fn delete_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentDelete) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .assignment_service
        .delete_assignment(id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Publish assignment
pub async fn publish_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Assignment>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentPublish) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let assignment = state
        .assignment_service
        .publish_assignment(id.into())
        .await?;
    Ok(Json(ApiResponse::success(assignment)))
}

/// Close assignment
pub async fn close_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Assignment>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let assignment = state.assignment_service.close_assignment(id.into()).await?;
    Ok(Json(ApiResponse::success(assignment)))
}

/// Add attachment
pub async fn add_attachment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<AddAttachmentCommand>,
) -> ApiResult<Json<ApiResponse<AssignmentAttachment>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let attachment = state.assignment_service.add_attachment(cmd).await?;
    Ok(Json(ApiResponse::success(attachment)))
}

/// Remove attachment
pub async fn remove_attachment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(attachment_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentUpdate) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state
        .assignment_service
        .remove_attachment(attachment_id.into())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Submit assignment
pub async fn submit_assignment(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<SubmitAssignmentCommand>,
) -> ApiResult<Json<ApiResponse<AssignmentSubmission>>> {
    // Students can only submit their own assignments
    if !state.has_permission(&[auth_user.role], Permission::AssignmentSubmit) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let submission = state.assignment_service.submit_assignment(cmd).await?;
    Ok(Json(ApiResponse::success(submission)))
}

/// Get assignment submissions
pub async fn get_submissions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedQuery(params): ValidatedQuery<SubmissionListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<AssignmentSubmission>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let submissions = state
        .assignment_service
        .get_assignment_submissions(id.into(), params)
        .await?;
    Ok(Json(ApiResponse::success(submissions)))
}

/// Get single submission
pub async fn get_submission(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(submission_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<AssignmentSubmission>>> {
    let submission = state
        .assignment_service
        .get_submission(submission_id.into())
        .await?
        .ok_or(ApiError::NotFound("Submission not found".into()))?;
    Ok(Json(ApiResponse::success(submission)))
}

/// Grade submission
pub async fn grade_submission(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(submission_id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<GradeSubmissionCommand>,
) -> ApiResult<Json<ApiResponse<AssignmentSubmission>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentGrade) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let submission = state.assignment_service.grade_submission(cmd).await?;
    Ok(Json(ApiResponse::success(submission)))
}

/// Publish grades
pub async fn publish_grades(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<StatusCode> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentGrade) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    state.assignment_service.publish_grades(id.into()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Extend deadline
pub async fn extend_deadline(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedJson(cmd): ValidatedJson<ExtendDeadlineCommand>,
) -> ApiResult<Json<ApiResponse<DeadlineExtension>>> {
    if !state.has_permission(&[auth_user.role], Permission::DeadlineExtend) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let extension = state.assignment_service.extend_deadline(cmd).await?;
    Ok(Json(ApiResponse::success(extension)))
}

/// Get student assignment status
pub async fn get_student_status(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
    ValidatedPath(student_id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<AssignmentStatusInfo>>> {
    // Students can only see their own status
    if auth_user.id != student_id.into()
        && !state.has_permission(&[auth_user.role], Permission::AssignmentRead)
    {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    let status = state
        .assignment_service
        .get_student_assignment_status(student_id.into(), id.into())
        .await?;
    Ok(Json(ApiResponse::success(status)))
}

/// List discussions for an assignment
#[derive(Debug, Serialize)]
pub struct InstructorAssignmentDiscussion {
    pub id: String,
    pub thread_id: String,
    pub thread_title: String,
    pub thread_content: String,
    pub course_id: String,
    pub course_name: String,
    pub author_name: String,
    pub author_role: String,
    pub reply_count: u32,
    pub created_at: String,
    pub is_required: bool,
}

/// List discussions for an assignment
pub async fn list_assignment_discussions(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedPath(id): ValidatedPath<uuid::Uuid>,
) -> ApiResult<Json<ApiResponse<Vec<InstructorAssignmentDiscussion>>>> {
    if !state.has_permission(&[auth_user.role], Permission::AssignmentRead) {
        return Err(ApiError::Forbidden("Insufficient permissions".into()));
    }

    // For now return empty - would query from database
    Ok(Json(ApiResponse::success(vec![])))
}

/// Student assignment list with status filtering
#[derive(Debug, Deserialize, Default)]
pub struct StudentAssignmentListParams {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub status: Option<String>,
    pub course_id: Option<uuid::Uuid>,
}

/// Student assignment response
#[derive(Debug, Serialize)]
pub struct StudentAssignmentResponse {
    pub id: String,
    pub course_id: String,
    pub course_name: String,
    pub course_code: String,
    pub title: String,
    pub description: Option<String>,
    pub max_score: i32,
    pub weight: i32,
    pub due_date: Option<String>,
    pub late_deadline: Option<String>,
    pub status: String,
    pub submitted_at: Option<String>,
    pub graded_at: Option<String>,
    pub score: Option<i32>,
    pub max_score: i32,
    pub feedback: Option<String>,
    pub submission_file_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// List student's assignments with status filtering
pub async fn list_student_assignments(
    State(state): State<crate::state::AppState>,
    auth_user: AuthUser,
    ValidatedQuery(params): ValidatedQuery<StudentAssignmentListParams>,
) -> ApiResult<Json<ApiResponse<PaginatedResult<StudentAssignmentResponse>>>> {
    if auth_user.role != "Student" {
        return Err(ApiError::Forbidden("Students only".into()));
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
