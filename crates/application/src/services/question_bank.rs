//! Question Bank Services

use crate::common::{
    BankQuestion, EntityId, PaginatedResult, Pagination, QuestionBankFilters,
    QuestionBankListParams, QuestionDifficulty, QuestionType, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::ExaminationQuestion;

/// Question Bank Service
#[async_trait]
pub trait QuestionBankService: Send + Sync {
    async fn create_question(&self, cmd: CreateBankQuestionCommand) -> DomainResult<BankQuestion>;
    async fn get_question(&self, id: EntityId) -> DomainResult<BankQuestion>;
    async fn update_question(
        &self,
        id: EntityId,
        cmd: UpdateBankQuestionCommand,
    ) -> DomainResult<BankQuestion>;
    async fn delete_question(&self, id: EntityId) -> DomainResult<()>;
    async fn list_questions(
        &self,
        params: QuestionBankListParams,
    ) -> DomainResult<PaginatedResult<BankQuestion>>;
    async fn import_questions(
        &self,
        examination_id: EntityId,
        question_ids: Vec<EntityId>,
    ) -> DomainResult<Vec<ExaminationQuestion>>;
    async fn export_questions(&self, examination_id: EntityId) -> DomainResult<Vec<BankQuestion>>;
    async fn get_by_course(&self, course_id: EntityId) -> DomainResult<Vec<BankQuestion>>;
    async fn get_by_tags(&self, tags: Vec<String>) -> DomainResult<Vec<BankQuestion>>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateBankQuestionCommand {
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOptionInput>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub explanation: Option<String>,
    pub tags: Vec<String>,
    pub difficulty: QuestionDifficulty,
    pub course_ids: Vec<EntityId>,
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
    pub difficulty: Option<QuestionDifficulty>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionOptionInput {
    pub text: String,
    pub is_correct: bool,
    pub order: u16,
}
