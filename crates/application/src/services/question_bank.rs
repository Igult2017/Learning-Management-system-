//! Question Bank Services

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
    pub difficulty: Difficulty,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuestionOptionInput {
    pub text: String,
    pub is_correct: bool,
    pub order: u16,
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

/// Paginated result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: Pagination) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            items,
            total,
            page: pagination.page,
            per_page: pagination.per_page,
            total_pages,
        }
    }
}