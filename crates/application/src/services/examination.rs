//! Examination and Quiz Management Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Examination Service
#[async_trait]
pub trait ExaminationService: Send + Sync {
    async fn create_examination(&self, cmd: CreateExaminationCommand) -> DomainResult<Examination>;
    async fn get_examination(&self, id: EntityId) -> DomainResult<Examination>;
    async fn get_examination_with_details(&self, id: EntityId) -> DomainResult<ExaminationDetails>;
    async fn update_examination(&self, id: EntityId, cmd: UpdateExaminationCommand) -> DomainResult<Examination>;
    async fn delete_examination(&self, id: EntityId) -> DomainResult<()>;
    async fn list_examinations(&self, params: ExaminationListParams) -> DomainResult<PaginatedResult<Examination>>;
    async fn publish_examination(&self, id: EntityId) -> DomainResult<Examination>;
    async fn cancel_examination(&self, id: EntityId) -> DomainResult<Examination>;
    async fn add_question(&self, cmd: AddExaminationQuestionCommand) -> DomainResult<ExaminationQuestion>;
    async fn update_question(&self, question_id: EntityId, cmd: UpdateExaminationQuestionCommand) -> DomainResult<ExaminationQuestion>;
    async fn delete_question(&self, question_id: EntityId) -> DomainResult<()>;
    async fn reorder_questions(&self, examination_id: EntityId, question_ids: Vec<EntityId>) -> DomainResult<()>;
    async fn start_attempt(&self, cmd: StartExaminationAttemptCommand) -> DomainResult<ExaminationAttempt>;
    async fn save_answer(&self, cmd: SaveAnswerCommand) -> DomainResult<StudentAnswer>;
    async fn submit_attempt(&self, cmd: SubmitExaminationAttemptCommand) -> DomainResult<ExaminationAttempt>;
    async fn auto_submit_attempt(&self, attempt_id: EntityId) -> DomainResult<ExaminationAttempt>;
    async fn get_attempt(&self, id: EntityId) -> DomainResult<ExaminationAttempt>;
    async fn get_student_attempts(&self, student_id: EntityId, examination_id: EntityId) -> DomainResult<Vec<ExaminationAttempt>>;
    async fn get_examination_attempts(&self, examination_id: EntityId, params: AttemptListParams) -> DomainResult<PaginatedResult<ExaminationAttempt>>;
    async fn grade_attempt(&self, cmd: GradeExaminationAttemptCommand) -> DomainResult<ExaminationAttempt>;
    async fn publish_results(&self, examination_id: EntityId) -> DomainResult<()>;
    async fn get_examination_statistics(&self, examination_id: EntityId) -> DomainResult<ExaminationStatistics>;
    async fn extend_attempt_time(&self, attempt_id: EntityId, additional_minutes: u16) -> DomainResult<ExaminationAttempt>;
    async fn is_examination_available(&self, examination_id: EntityId, student_id: EntityId) -> DomainResult<AvailabilityInfo>;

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
    async fn add_question(&self, cmd: AddQuizQuestionCommand) -> DomainResult<QuizQuestion>;
    async fn update_question(&self, question_id: EntityId, cmd: UpdateQuizQuestionCommand) -> DomainResult<QuizQuestion>;
    async fn delete_question(&self, question_id: EntityId) -> DomainResult<()>;
    async fn reorder_questions(&self, quiz_id: EntityId, question_ids: Vec<EntityId>) -> DomainResult<()>;
    async fn start_attempt(&self, cmd: StartQuizAttemptCommand) -> DomainResult<QuizAttempt>;
    async fn save_answer(&self, cmd: SaveQuizAnswerCommand) -> DomainResult<QuizAnswer>;
    async fn submit_attempt(&self, cmd: SubmitQuizAttemptCommand) -> DomainResult<QuizAttempt>;
    async fn get_attempt(&self, id: EntityId) -> DomainResult<QuizAttempt>;
    async fn get_student_attempts(&self, student_id: EntityId, quiz_id: EntityId) -> DomainResult<Vec<QuizAttempt>>;
    async fn grade_attempt(&self, attempt_id: EntityId) -> DomainResult<QuizAttempt>;
    async fn publish_results(&self, quiz_id: EntityId) -> DomainResult<()>;

/// Question Bank Service
#[async_trait]
pub trait QuestionBankService: Send + Sync {
    async fn create_question(&self, cmd: CreateBankQuestionCommand) -> DomainResult<BankQuestion>;
    async fn get_question(&self, id: EntityId) -> DomainResult<BankQuestion>;
    async fn update_question(&self, id: EntityId, cmd: UpdateBankQuestionCommand) -> DomainResult<BankQuestion>;
    async fn delete_question(&self, id: EntityId) -> DomainResult<()>;
    async fn list_questions(&self, params: QuestionBankListParams) -> DomainResult<PaginatedResult<BankQuestion>>;
    async fn import_questions(&self, examination_id: EntityId, question_ids: Vec<EntityId>) -> DomainResult<Vec<ExaminationQuestion>>;
    async fn export_questions(&self, examination_id: EntityId) -> DomainResult<Vec<BankQuestion>>;

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateExaminationCommand {
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub max_score: u16,
    pub weight: Percentage,
    pub available_from: DateTime<Utc>,
    pub available_until: DateTime<Utc>,
    pub duration_minutes: u16,
    pub max_attempts: u8,
    pub randomize_questions: bool,
    pub randomize_options: bool,
    pub show_results_immediately: bool,
    pub result_publish_date: Option<DateTime<Utc>>,
    pub pass_mark: Percentage,
    pub allow_review: bool,
    pub require_lockdown_browser: bool,
    pub additional_time_per_student: HashMap<EntityId, u16>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateExaminationCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub max_score: Option<u16>,
    pub weight: Option<Percentage>,
    pub available_from: Option<DateTime<Utc>>,
    pub available_until: Option<DateTime<Utc>>,
    pub duration_minutes: Option<u16>,
    pub max_attempts: Option<u8>,
    pub randomize_questions: Option<bool>,
    pub randomize_options: Option<bool>,
    pub show_results_immediately: Option<bool>,
    pub result_publish_date: Option<DateTime<Utc>>,
    pub pass_mark: Option<Percentage>,
    pub allow_review: Option<bool>,
    pub require_lockdown_browser: Option<bool>,
    pub additional_time_per_student: Option<HashMap<EntityId, u16>>,
    pub status: Option<ExaminationStatus>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExaminationListParams {
    pub pagination: Pagination,
    pub filters: ExaminationFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExaminationFilters {
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<ExaminationStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddExaminationQuestionCommand {
    pub examination_id: EntityId,
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOptionInput>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub order: u16,
    pub explanation: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionOptionInput {
    pub text: String,
    pub is_correct: bool,
    pub order: u16,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateExaminationQuestionCommand {
    pub question_text: Option<String>,
    pub question_type: Option<QuestionType>,
    pub options: Option<Vec<QuestionOptionInput>>,
    pub correct_answer: Option<String>,
    pub points: Option<u16>,
    pub order: Option<u16>,
    pub explanation: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StartExaminationAttemptCommand {
    pub examination_id: EntityId,
    pub student_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SaveAnswerCommand {
    pub attempt_id: EntityId,
    pub question_id: EntityId,
    pub answer_text: Option<String>,
    pub selected_options: Vec<EntityId>,
    pub matched_pairs: Vec<MatchedPairInput>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MatchedPairInput {
    pub left_id: EntityId,
    pub right_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmitExaminationAttemptCommand {
    pub attempt_id: EntityId,
    pub student_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AttemptListParams {
    pub pagination: Pagination,
    pub filters: AttemptFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AttemptFilters {
    pub student_id: Option<EntityId>,
    pub status: Option<AttemptStatus>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeExaminationAttemptCommand {
    pub attempt_id: EntityId,
    pub graded_by: EntityId,
    pub scores: Vec<QuestionScore>,
    pub feedback: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionScore {
    pub question_id: EntityId,
    pub points_earned: u16,
    pub is_correct: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateQuizCommand {
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub opens_at: DateTime<Utc>,
    pub closes_at: DateTime<Utc>,
    pub time_limit_minutes: Option<u16>,
    pub max_attempts: u8,
    pub randomize_questions: bool,
    pub randomize_options: bool,
    pub show_correct_answers: bool,
    pub show_results_after_attempt: bool,
    pub result_publish_date: Option<DateTime<Utc>>,
    pub pass_mark: Percentage,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateQuizCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub opens_at: Option<DateTime<Utc>>,
    pub closes_at: Option<DateTime<Utc>>,
    pub time_limit_minutes: Option<u16>,
    pub max_attempts: Option<u8>,
    pub randomize_questions: Option<bool>,
    pub randomize_options: Option<bool>,
    pub show_correct_answers: Option<bool>,
    pub show_results_after_attempt: Option<bool>,
    pub result_publish_date: Option<DateTime<Utc>>,
    pub pass_mark: Option<Percentage>,
    pub status: Option<QuizStatus>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuizListParams {
    pub pagination: Pagination,
    pub filters: QuizFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct QuizFilters {
    pub search: Option<String>,
    pub course_id: Option<EntityId>,
    pub lecturer_id: Option<EntityId>,
    pub status: Option<QuizStatus>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AddQuizQuestionCommand {
    pub quiz_id: EntityId,
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOptionInput>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub order: u16,
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateQuizQuestionCommand {
    pub question_text: Option<String>,
    pub question_type: Option<QuestionType>,
    pub options: Option<Vec<QuestionOptionInput>>,
    pub correct_answer: Option<String>,
    pub points: Option<u16>,
    pub order: Option<u16>,
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StartQuizAttemptCommand {
    pub quiz_id: EntityId,
    pub student_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SaveQuizAnswerCommand {
    pub attempt_id: EntityId,
    pub question_id: EntityId,
    pub answer_text: Option<String>,
    pub selected_options: Vec<EntityId>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubmitQuizAttemptCommand {
    pub attempt_id: EntityId,
    pub student_id: EntityId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateBankQuestionCommand {
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOptionInput>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub explanation: Option<String>,
    pub tags: Vec<String>,
    pub difficulty: Difficulty,
    pub course_ids: Vec<EntityId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateBankQuestionCommand {
    pub question_text: Option<String>,
    pub question_type: Option<QuestionType>,
    pub options: Option<Vec<QuestionOptionInput>>,
    pub correct_answer: Option<String>,
    pub points: Option<u16>,
    pub explanation: Option<String>,
    pub tags: Option<Vec<String>>,
    pub difficulty: Option<Difficulty>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionBankListParams {
    pub pagination: Pagination,
    pub filters: QuestionBankFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct QuestionBankFilters {
    pub search: Option<String>,
    pub question_type: Option<QuestionType>,
    pub difficulty: Option<Difficulty>,
    pub tags: Vec<String>,
    pub course_id: Option<EntityId>,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExaminationDetails {
    pub examination: Examination,
    pub questions: Vec<ExaminationQuestion>,
    pub attempt_count: u32,
    pub completion_rate: f32,
    pub average_score: Option<f32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuizDetails {
    pub quiz: Quiz,
    pub questions: Vec<QuizQuestion>,
    pub attempt_count: u32,
    pub average_score: Option<f32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExaminationStatistics {
    pub examination_id: EntityId,
    pub total_attempts: u32,
    pub completed_attempts: u32,
    pub in_progress_attempts: u32,
    pub average_score: Option<f32>,
    pub median_score: Option<f32>,
    pub pass_rate: f32,
    pub question_statistics: Vec<QuestionStatistics>,
    pub score_distribution: HashMap<String, u32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionStatistics {
    pub question_id: EntityId,
    pub correct_rate: f32,
    pub average_points: f32,
    pub discrimination_index: Option<f32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AvailabilityInfo {
    pub available: bool,
    pub reason: Option<String>,
    pub available_from: DateTime<Utc>,
    pub available_until: DateTime<Utc>,
    pub duration_minutes: u16,
    pub attempts_used: u8,
    pub max_attempts: u8,
    pub additional_time_minutes: u16,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BankQuestion {
    pub id: EntityId,
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOption>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub explanation: Option<String>,
    pub tags: Vec<String>,
    pub difficulty: Difficulty,
    pub course_ids: Vec<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}