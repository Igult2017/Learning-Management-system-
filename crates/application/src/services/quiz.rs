//! Quiz Management Services

use crate::common::{
    EntityId, PaginatedResult, Pagination, QuestionOption, QuestionType, Quiz, QuizAnswer,
    QuizAttempt, QuizFilters, QuizListParams, QuizQuestion, QuizStatusInfo, QuizType, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Quiz Service
#[async_trait]
pub trait QuizService: Send + Sync {
    async fn create_quiz(&self, cmd: CreateQuizCommand) -> DomainResult<Quiz>;
    async fn get_quiz(&self, id: EntityId) -> DomainResult<Quiz>;
    async fn get_quiz_with_details(&self, id: EntityId) -> DomainResult<QuizDetails>;
    async fn update_quiz(&self, id: EntityId, cmd: UpdateQuizCommand) -> DomainResult<Quiz>;
    async fn delete_quiz(&self, id: EntityId) -> DomainResult<()>;
    async fn list_quizzes(&self, params: QuizListParams) -> DomainResult<PaginatedResult<Quiz>>;
    async fn publish_quiz(&self, id: EntityId) -> DomainResult<Quiz>;
    async fn close_quiz(&self, id: EntityId) -> DomainResult<Quiz>;
    async fn start_quiz_attempt(&self, cmd: StartQuizAttemptCommand) -> DomainResult<QuizAttempt>;
    async fn submit_quiz_attempt(&self, cmd: SubmitQuizAttemptCommand)
        -> DomainResult<QuizAttempt>;
    async fn get_quiz_attempt(&self, id: EntityId) -> DomainResult<QuizAttempt>;
    async fn get_student_quiz_attempts(
        &self,
        student_id: EntityId,
        quiz_id: EntityId,
    ) -> DomainResult<Vec<QuizAttempt>>;
    async fn grade_quiz_attempt(&self, cmd: GradeQuizAttemptCommand) -> DomainResult<QuizAttempt>;
    async fn publish_quiz_results(&self, quiz_id: EntityId) -> DomainResult<()>;
    async fn get_student_quiz_status(
        &self,
        student_id: EntityId,
        quiz_id: EntityId,
    ) -> DomainResult<QuizStatusInfo>;
}

/// Quiz Question Service
#[async_trait]
pub trait QuizQuestionService: Send + Sync {
    async fn add_question(&self, cmd: AddQuizQuestionCommand) -> DomainResult<QuizQuestion>;
    async fn update_question(
        &self,
        id: EntityId,
        cmd: UpdateQuizQuestionCommand,
    ) -> DomainResult<QuizQuestion>;
    async fn delete_question(&self, id: EntityId) -> DomainResult<()>;
    async fn get_question(&self, id: EntityId) -> DomainResult<QuizQuestion>;
    async fn list_quiz_questions(&self, quiz_id: EntityId) -> DomainResult<Vec<QuizQuestion>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateQuizCommand {
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub quiz_type: QuizType,
    pub time_limit_minutes: Option<u32>,
    pub max_attempts: u8,
    pub shuffle_questions: bool,
    pub show_correct_answers: bool,
    pub available_from: DateTime<Utc>,
    pub available_until: DateTime<Utc>,
    pub passing_score: Option<u8>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateQuizCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub time_limit_minutes: Option<u32>,
    pub max_attempts: Option<u8>,
    pub shuffle_questions: Option<bool>,
    pub show_correct_answers: Option<bool>,
    pub available_from: Option<DateTime<Utc>>,
    pub available_until: Option<DateTime<Utc>>,
    pub passing_score: Option<u8>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StartQuizAttemptCommand {
    pub quiz_id: EntityId,
    pub student_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmitQuizAttemptCommand {
    pub attempt_id: EntityId,
    pub answers: Vec<QuizAnswerInput>,
    pub submitted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuizAnswerInput {
    pub question_id: EntityId,
    pub answer: serde_json::Value,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeQuizAttemptCommand {
    pub attempt_id: EntityId,
    pub graded_by: EntityId,
    pub scores: Vec<QuestionScoreInput>,
    pub feedback: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionScoreInput {
    pub question_id: EntityId,
    pub score: f32,
    pub max_score: f32,
    pub feedback: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddQuizQuestionCommand {
    pub quiz_id: EntityId,
    pub question_type: QuestionType,
    pub question_text: String,
    pub options: Option<Vec<QuestionOption>>,
    pub correct_answer: serde_json::Value,
    pub points: f32,
    pub order: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateQuizQuestionCommand {
    pub question_text: Option<String>,
    pub options: Option<Vec<QuestionOption>>,
    pub correct_answer: Option<serde_json::Value>,
    pub points: Option<f32>,
    pub order: Option<u32>,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuizDetails {
    pub quiz: Quiz,
    pub questions: Vec<QuizQuestion>,
    pub course_name: Option<String>,
    pub lecturer_name: Option<String>,
    pub attempt_count: u32,
    pub average_score: Option<f32>,
}
