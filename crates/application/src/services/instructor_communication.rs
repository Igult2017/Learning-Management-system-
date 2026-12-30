//! Instructor Communication Services

use crate::common::{
    EntityId, InstructorCommunication, InstructorCommunicationTemplate, InstructorCommunicationFilters,
    InstructorCommunicationListParams, InstructorStudent, InstructorStudentFilters,
    InstructorStudentListParams, PaginatedResult, Pagination, Sort,
};
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};

/// Instructor Communication Service
#[async_trait]
pub trait InstructorCommunicationService: Send + Sync {
    async fn get_course_students(
        &self,
        course_id: EntityId,
        params: InstructorStudentListParams,
    ) -> DomainResult<PaginatedResult<InstructorStudent>>;

    async fn get_all_instructor_students(
        &self,
        instructor_id: EntityId,
        params: InstructorStudentListParams,
    ) -> DomainResult<PaginatedResult<InstructorStudent>>;

    async fn send_communication(
        &self,
        instructor_id: EntityId,
        cmd: SendInstructorCommunicationCommand,
    ) -> DomainResult<InstructorCommunication>;

    async fn list_communication_history(
        &self,
        instructor_id: EntityId,
        params: InstructorCommunicationListParams,
    ) -> DomainResult<PaginatedResult<InstructorCommunication>>;

    async fn list_templates(
        &self,
        instructor_id: EntityId,
        params: InstructorCommunicationListParams,
    ) -> DomainResult<PaginatedResult<InstructorCommunicationTemplate>>;

    async fn create_template(
        &self,
        instructor_id: EntityId,
        cmd: CreateInstructorCommunicationTemplateCommand,
    ) -> DomainResult<InstructorCommunicationTemplate>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendInstructorCommunicationCommand {
    pub course_id: Option<EntityId>,
    pub recipient_type: String,
    pub recipient_ids: Option<Vec<EntityId>>,
    pub subject: String,
    pub message: String,
    pub channel: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateInstructorCommunicationTemplateCommand {
    pub name: String,
    pub subject: String,
    pub body: String,
    pub channel: String,
}