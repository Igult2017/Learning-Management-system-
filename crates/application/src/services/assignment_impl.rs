//! Assignment Service Implementation

use crate::common::{
    Assignment, AssignmentAttachment, AssignmentFilters, AssignmentListParams,
    AssignmentQuestion, AssignmentQuestionType, AssignmentStatus, CourseEnrollment,
    CreateAssignmentQuestionCommand, CreateAssignmentCommand,
    DeadlineExtension, DeadlineExtensionStatus, EntityId,
    PaginatedResult, Pagination, Percentage, Sort,
    SubmissionFilters, SubmissionListParams,
    UpdateAssignmentQuestionCommand, UpdateAssignmentCommand,
    AssignmentDetails, AssignmentQuestion, AssignmentSubmission,
    EnrollmentStatus, CourseEnrollmentInfo,
    StudentAssignment, StudentAssignmentListParams,
};
use crate::services::assignment::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::enums::EnrollmentType;
use infrastructure::repositories::{AssignmentQuestionRepository, AssignmentRepository, AssignmentAttachmentRepository, AssignmentSubmissionRepository, CourseRepository, EnrollmentRepository, StudentRepository};
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Assignment Service Implementation
pub struct AssignmentServiceImpl {
    pool: PgPool,
    assignment_repo: Arc<dyn AssignmentRepository>,
    assignment_question_repo: Arc<dyn AssignmentQuestionRepository>,
    assignment_attachment_repo: Arc<dyn AssignmentAttachmentRepository>,
    assignment_submission_repo: Arc<dyn AssignmentSubmissionRepository>,
    course_repo: Arc<dyn CourseRepository>,
    enrollment_repo: Arc<dyn EnrollmentRepository>,
    student_repo: Arc<dyn StudentRepository>,
}

impl AssignmentServiceImpl {
    pub fn new(
        pool: PgPool,
        assignment_repo: Arc<dyn AssignmentRepository>,
        assignment_question_repo: Arc<dyn AssignmentQuestionRepository>,
        assignment_attachment_repo: Arc<dyn AssignmentAttachmentRepository>,
        assignment_submission_repo: Arc<dyn AssignmentSubmissionRepository>,
        course_repo: Arc<dyn CourseRepository>,
        enrollment_repo: Arc<dyn EnrollmentRepository>,
        student_repo: Arc<dyn StudentRepository>,
    ) -> Self {
        Self {
            pool,
            assignment_repo,
            assignment_question_repo,
            assignment_attachment_repo,
            assignment_submission_repo,
            course_repo,
            enrollment_repo,
            student_repo,
        }
    }

    fn map_assignment(&self, row: sqlx::postgres::PgRow) -> Assignment {
        Assignment {
            id: EntityId::from(Uuid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            course_id: EntityId::from(Uuid::from_bytes(row.get::<Uuid, _>("course_id").into_bytes())),
            title: row.get("title"),
            description: row.get("description"),
            instructions: row.get("instructions"),
            max_score: row.get("max_score"),
            weight: row.get("weight"),
            due_date: row.get("due_date"),
            late_deadline: row.get("late_deadline"),
            grace_period_minutes: row.get("grace_period_minutes"),
            late_penalty_per_day: row.get("late_penalty_per_day"),
            allowed_file_types: row.get("allowed_file_types"),
            max_file_size_mb: row.get("max_file_size_mb"),
            max_submission_attempts: row.get("max_submission_attempts"),
            allow_resubmission: row.get("allow_resubmission"),
            resubmission_deadline: row.get("resubmission_deadline"),
            plagiarism_check: row.get("plagiarism_check"),
            grade_publish_date: row.get("grade_publish_date"),
            is_group_assignment: row.get("is_group_assignment"),
            max_group_size: row.get("max_group_size"),
            status: row.get("status"),
            release_date: row.get("release_date"),
            auto_open_date: row.get("auto_open_date"),
            auto_close_date: row.get("auto_close_date"),
            is_scheduled: row.get("is_scheduled"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }

    fn map_question(&self, row: sqlx::postgres::PgRow) -> AssignmentQuestion {
        AssignmentQuestion {
            id: EntityId::from(Uuid::from_bytes(row.get::<Uuid, _>("id").into_bytes())),
            assignment_id: EntityId::from(Uuid::from_bytes(row.get::<Uuid, _>("assignment_id").into_bytes())),
            question_text: row.get("question_text"),
            question_type: row.get("question_type"),
            options: row.get("options"),
            correct_answer: row.get("correct_answer"),
            points: row.get("points"),
            order_index: row.get("order_index"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            version: row.get("version"),
        }
    }

    async fn check_and_auto_close(&self, assignment: &Assignment) -> DomainResult<()> {
        let now = Utc::now();
        
        // Check if assignment should be auto-closed
        if assignment.is_scheduled && assignment.auto_close_date.is_some() {
            let auto_close = assignment.auto_close_date.unwrap();
            if auto_close <= now && assignment.status != "closed" {
                // Auto-close the assignment
                let mut updated = assignment.clone();
                updated.status = "closed".to_string();
                updated.updated_at = Utc::now();
                updated.version += 1;
                self.assignment_repo.update(&updated).await?;
                
                // Prevent further submissions by updating status
                // This will be enforced in submit_assignment
            }
        }
        
        Ok(())
    }
}

#[async_trait]
impl AssignmentService for AssignmentServiceImpl {
    async fn create_assignment(&self, cmd: CreateAssignmentCommand) -> DomainResult<Assignment> {
        let now = Utc::now();
        
        // Determine status based on scheduling
        let status = if cmd.is_scheduled && cmd.auto_open_date.is_some() {
            let auto_open = cmd.auto_open_date.unwrap();
            if auto_open > Utc::now() {
                "scheduled"
            } else {
                "published"
            }
        } else {
            "draft"
        };

        let assignment = Assignment {
            id: EntityId::new(),
            course_id: cmd.course_id,
            title: cmd.title,
            description: cmd.description,
            instructions: cmd.instructions,
            max_score: cmd.max_score as f64,
            weight: cmd.weight,
            due_date: Some(cmd.due_date),
            late_deadline: cmd.late_deadline,
            grace_period_minutes: cmd.grace_period_minutes,
            late_penalty_per_day: cmd.late_penalty_per_day as f64,
            allowed_file_types: cmd.allowed_file_types,
            max_file_size_mb: cmd.max_file_size_mb,
            max_submission_attempts: cmd.max_submission_attempts,
            allow_resubmission: cmd.allow_resubmission,
            resubmission_deadline: cmd.resubmission_deadline,
            plagiarism_check: cmd.plagiarism_check,
            grade_publish_date: cmd.grade_publish_date,
            is_group_assignment: cmd.is_group_assignment,
            max_group_size: cmd.max_group_size,
            status: status.to_string(),
            release_date: Some(cmd.release_date),
            auto_open_date: cmd.auto_open_date,
            auto_close_date: cmd.auto_close_date,
            is_scheduled: cmd.is_scheduled,
            created_at: now,
            updated_at: now,
            version: 1,
        };

        // Save assignment
        self.assignment_repo.create(&assignment).await?;

        // Create questions if provided
        if let Some(questions) = cmd.questions {
            for q in questions {
                let question = AssignmentQuestion {
                    id: EntityId::new(),
                    assignment_id: assignment.id,
                    question_text: q.question_text,
                    question_type: q.question_type,
                    options: q.options,
                    correct_answer: q.correct_answer,
                    points: q.points,
                    order_index: q.order_index,
                    created_at: now,
                    updated_at: now,
                    version: 1,
                };
                self.assignment_question_repo.create(&question).await?;
            }
        }

        Ok(assignment)
    }

    async fn get_assignment(&self, id: EntityId) -> DomainResult<Assignment> {
        self.assignment_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Assignment not found".into()))
    }

    async fn get_assignment_with_details(&self, id: EntityId) -> DomainResult<AssignmentDetails> {
        let assignment = self.get_assignment(id).await?;
        
        // Check and auto-close if needed
        self.check_and_auto_close(&assignment).await?;
        
        let questions = self.assignment_question_repo.list_by_assignment(id).await?;
        let attachments = self.assignment_attachment_repo.list_by_assignment(id).await?;
        
        // Get submission count
        let submissions = self.assignment_submission_repo
            .get_assignment_submissions(id)
            .await?;
        
        Ok(AssignmentDetails {
            assignment,
            attachments,
            questions,
            submission_count: submissions.len() as u32,
        })
    }

    async fn update_assignment(
        &self,
        id: EntityId,
        cmd: UpdateAssignmentCommand,
    ) -> DomainResult<Assignment> {
        let mut assignment = self.get_assignment(id).await?;
        
        if let Some(title) = cmd.title { assignment.title = title; }
        if let Some(description) = cmd.description { assignment.description = Some(description); }
        if let Some(instructions) = cmd.instructions { assignment.instructions = Some(instructions); }
        if let Some(max_score) = cmd.max_score { assignment.max_score = max_score as f64; }
        if let Some(weight) = cmd.weight { assignment.weight = weight; }
        if let Some(release_date) = cmd.release_date { assignment.release_date = Some(release_date); }
        if let Some(due_date) = cmd.due_date { assignment.due_date = Some(due_date); }
        if let Some(late_deadline) = cmd.late_deadline { assignment.late_deadline = Some(late_deadline); }
        if let Some(grace_period_minutes) = cmd.grace_period_minutes { assignment.grace_period_minutes = grace_period_minutes; }
        if let Some(late_penalty_per_day) = cmd.late_penalty_per_day { assignment.late_penalty_per_day = late_penalty_per_day as f64; }
        if let Some(allowed_file_types) = cmd.allowed_file_types { assignment.allowed_file_types = allowed_file_types; }
        if let Some(max_file_size_mb) = cmd.max_file_size_mb { assignment.max_file_size_mb = max_file_size_mb; }
        if let Some(max_submission_attempts) = cmd.max_submission_attempts { assignment.max_submission_attempts = max_submission_attempts; }
        if let Some(allow_resubmission) = cmd.allow_resubmission { assignment.allow_resubmission = allow_resubmission; }
        if let Some(resubmission_deadline) = cmd.resubmission_deadline { assignment.resubmission_deadline = Some(resubmission_deadline); }
        if let Some(plagiarism_check) = cmd.plagiarism_check { assignment.plagiarism_check = plagiarism_check; }
        if let Some(grade_publish_date) = cmd.grade_publish_date { assignment.grade_publish_date = Some(grade_publish_date); }
        if let Some(status) = cmd.status { assignment.status = status; }
        
        // Scheduling updates
        if let Some(auto_open_date) = cmd.auto_open_date { assignment.auto_open_date = Some(auto_open_date); }
        if let Some(auto_close_date) = cmd.auto_close_date { assignment.auto_close_date = Some(auto_close_date); }
        if let Some(is_scheduled) = cmd.is_scheduled { assignment.is_scheduled = is_scheduled; }
        
        assignment.updated_at = Utc::now();
        assignment.version += 1;
        
        self.assignment_repo.update(&assignment).await
    }

    async fn delete_assignment(&self, id: EntityId) -> DomainResult<()> {
        // Delete questions first
        let questions = self.assignment_question_repo.list_by_assignment(id).await?;
        for q in questions {
            self.assignment_question_repo.delete(q.id).await?;
        }
        
        // Delete attachments
        let attachments = self.assignment_attachment_repo.list_by_assignment(id).await?;
        for a in attachments {
            self.assignment_attachment_repo.delete(a.id).await?;
        }
        
        self.assignment_repo.delete(id).await
    }

    async fn list_assignments(
        &self,
        params: AssignmentListParams,
    ) -> DomainResult<PaginatedResult<Assignment>> {
        let pagination = Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };
        
        let rows = sqlx::query!(
            "SELECT * FROM assignments ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            pagination.per_page as i64,
            ((pagination.page - 1) * pagination.per_page) as i64
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        
        let total = sqlx::query_scalar!("SELECT COUNT(*) FROM assignments")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DomainError::Database(e.to_string()))?
            .unwrap_or(0) as u64;
        
        let assignments: Vec<Assignment> = rows.into_iter().map(|r| self.map_assignment(r)).collect();
        
        Ok(PaginatedResult::new(assignments, total, pagination))
    }

    async fn publish_assignment(&self, id: EntityId) -> DomainResult<Assignment> {
        let mut assignment = self.get_assignment(id).await?;
        assignment.status = "published".to_string();
        assignment.updated_at = Utc::now();
        assignment.version += 1;
        self.assignment_repo.update(&assignment).await
    }

    async fn close_assignment(&self, id: EntityId) -> DomainResult<Assignment> {
        let mut assignment = self.get_assignment(id).await?;
        assignment.status = "closed".to_string();
        assignment.updated_at = Utc::now();
        assignment.version += 1;
        self.assignment_repo.update(&assignment).await
    }

    async fn add_attachment(&self, cmd: AddAttachmentCommand) -> DomainResult<AssignmentAttachment> {
        // Implementation would go here
        unimplemented!()
    }

    async fn remove_attachment(&self, attachment_id: EntityId) -> DomainResult<()> {
        unimplemented!()
    }

    async fn submit_assignment(
        &self,
        cmd: SubmitAssignmentCommand,
    ) -> DomainResult<AssignmentSubmission> {
        // Check if assignment is open for submissions
        let assignment = self.get_assignment(cmd.assignment_id).await?;
        
        // Check if assignment is open for submissions
        let now = Utc::now();
        if assignment.status == "closed" {
            return Err(DomainError::Validation("Assignment is closed for submissions".into()));
        }
        
        // Check if past due date (and not in grace period)
        if let Some(due_date) = assignment.due_date {
            if now > due_date {
                let grace_end = due_date + chrono::Duration::minutes(assignment.grace_period_minutes as i64);
                if now > grace_end && !assignment.allow_resubmission {
                    return Err(DomainError::Validation("Assignment submission deadline has passed".into()));
                }
            }
        }
        
        // Check auto-close
        if assignment.is_scheduled {
            if let Some(auto_close) = assignment.auto_close_date {
                if Utc::now() >= auto_close {
                    return Err(DomainError::Validation("Assignment has been automatically closed".into()));
                }
            }
        }
        
        // Check submission attempts
        let existing = self.assignment_submission_repo
            .get_latest_submission(cmd.student_id, cmd.assignment_id)
            .await?;
        
        let attempt_number = match existing {
            Some(_) => {
                if !assignment.allow_resubmission {
                    return Err(DomainError::Validation("Resubmission not allowed".into()));
                }
                // Count existing submissions
                let submissions = self.assignment_submission_repo
                    .get_student_submissions(cmd.student_id, cmd.assignment_id)
                    .await?;
                if submissions.len() >= assignment.max_submission_attempts as usize {
                    return Err(DomainError::Validation("Maximum submission attempts reached".into()));
                }
                submissions.len() + 1
            }
            None => 1,
        };
        
        let submission = AssignmentSubmission {
            id: EntityId::new(),
            assignment_id: cmd.assignment_id,
            student_id: cmd.student_id,
            group_id: cmd.group_id,
            content: cmd.content,
            files: cmd.files,
            status: "submitted".to_string(),
            submitted_at: Some(Utc::now()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };
        
        // Save submission
        // self.assignment_submission_repo.create(&submission).await?;
        
        Ok(submission)
    }

    async fn get_submission(&self, id: EntityId) -> DomainResult<AssignmentSubmission> {
        unimplemented!()
    }

    async fn get_student_submissions(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<Vec<AssignmentSubmission>> {
        unimplemented!()
    }

    async fn get_assignment_submissions(
        &self,
        assignment_id: EntityId,
        params: SubmissionListParams,
    ) -> DomainResult<PaginatedResult<AssignmentSubmission>> {
        unimplemented!()
    }

    async fn grade_submission(
        &self,
        cmd: GradeSubmissionCommand,
    ) -> DomainResult<AssignmentSubmission> {
        unimplemented!()
    }

    async fn publish_grades(&self, assignment_id: EntityId) -> DomainResult<()> {
        unimplemented!()
    }

    async fn extend_deadline(&self, cmd: ExtendDeadlineCommand) -> DomainResult<DeadlineExtension> {
        unimplemented!()
    }

    async fn get_student_assignment_status(
        &self,
        student_id: EntityId,
        assignment_id: EntityId,
    ) -> DomainResult<AssignmentStatusInfo> {
        unimplemented!()
    }

    // Question management
    async fn add_question(&self, cmd: CreateAssignmentQuestionCommand) -> DomainResult<AssignmentQuestion> {
        let now = Utc::now();
        
        // Verify assignment exists
        self.get_assignment(cmd.assignment_id).await?;
        
        // Get the next order index
        let questions = self.assignment_question_repo.list_by_assignment(cmd.assignment_id).await?;
        let order_index = questions.len() as i32;
        
        let question = AssignmentQuestion {
            id: EntityId::new(),
            assignment_id: cmd.assignment_id,
            question_text: cmd.question_text,
            question_type: cmd.question_type,
            options: cmd.options,
            correct_answer: cmd.correct_answer,
            points: cmd.points,
            order_index: cmd.order_index,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };
        
        self.assignment_question_repo.create(&question).await?;
        Ok(question)
    }

    async fn update_question(
        &self,
        question_id: EntityId,
        cmd: UpdateAssignmentQuestionCommand,
    ) -> DomainResult<AssignmentQuestion> {
        let mut question = self.assignment_question_repo
            .get_by_id(question_id)
            .await?
            .ok_or(DomainError::NotFound("Question not found".into()))?;
        
        if let Some(text) = cmd.question_text { question.question_text = text; }
        if let Some(qtype) = cmd.question_type { question.question_type = qtype; }
        if let Some(options) = cmd.options { question.options = Some(options); }
        if let Some(answer) = cmd.correct_answer { question.correct_answer = Some(answer); }
        if let Some(points) = cmd.points { question.points = points; }
        if let Some(order) = cmd.order_index { question.order_index = order; }
        
        question.updated_at = Utc::now();
        question.version += 1;
        
        self.assignment_question_repo.update(&question).await
    }

    async fn delete_question(&self, question_id: EntityId) -> DomainResult<()> {
        self.assignment_question_repo.delete(question_id).await
    }

    async fn list_questions(&self, assignment_id: EntityId) -> DomainResult<Vec<AssignmentQuestion>> {
        self.assignment_question_repo.list_by_assignment(assignment_id).await
    }

    // Scheduling
    async fn schedule_assignment(
        &self,
        assignment_id: EntityId,
        auto_open: Option<DateTime<Utc>>,
        auto_close: Option<DateTime<Utc>>,
    ) -> DomainResult<Assignment> {
        let mut assignment = self.get_assignment(assignment_id).await?;
        
        assignment.auto_open_date = auto_open;
        assignment.auto_close_date = auto_close;
        assignment.is_scheduled = auto_open.is_some() || auto_close.is_some();
        
        // Update status based on scheduling
        if let Some(open) = auto_open {
            if open > Utc::now() {
                assignment.status = "scheduled".to_string();
            }
        }
        
        assignment.updated_at = Utc::now();
        assignment.version += 1;
        
        self.assignment_repo.update(&assignment).await
    }

    async fn check_and_update_scheduled_assignments(&self) -> DomainResult<()> {
        let now = Utc::now();
        
        // Get all scheduled assignments
        let assignments = sqlx::query!(
            "SELECT * FROM assignments WHERE is_scheduled = true AND status IN ('scheduled', 'published')"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Database(e.to_string()))?;
        
        for row in assignments {
            let mut assignment = self.map_assignment(row);
            let mut updated = false;
            
            // Check if should auto-open
            if assignment.status == "scheduled" {
                if let Some(auto_open) = assignment.auto_open_date {
                    if auto_open <= Utc::now() {
                        assignment.status = "published".to_string();
                        updated = true;
                    }
                }
            }
            
            // Check if should auto-close
            if assignment.status == "published" {
                if let Some(auto_close) = assignment.auto_close_date {
                    if auto_close <= Utc::now() {
                        assignment.status = "closed".to_string();
                        updated = true;
                    }
                }
            }
            
            if updated {
                assignment.updated_at = Utc::now();
                assignment.version += 1;
                self.assignment_repo.update(&assignment).await?;
            }
        }
        
        Ok(())
    }

    async fn list_student_assignments(
        &self,
        student_id: EntityId,
        params: StudentAssignmentListParams,
    ) -> DomainResult<PaginatedResult<StudentAssignment>> {
        let pagination = params.pagination;
        
        // For now return empty - would need proper query building with dynamic parameters
        Ok(PaginatedResult::new(vec![], 0, pagination))
    }
}