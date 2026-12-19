//! Grading and Results Services

use crate::common::{
    AcademicStanding, ClassStatistics, EntityId, ExportFormat, Grade, GradeCalculation,
    GradeDistribution, GradeLetter, GradingSchemeValidation, PaginatedResult, Pagination,
    Percentage, ResultApproval, Sort, StudentGrade, Transcript, UpdateGradeCommand,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Grading Service
#[async_trait]
pub trait GradingService: Send + Sync {
    async fn calculate_course_grade(
        &self,
        enrollment_id: EntityId,
    ) -> DomainResult<GradeCalculation>;
    async fn publish_grades(&self, course_id: EntityId, lecturer_id: EntityId) -> DomainResult<()>;
    async fn approve_results(
        &self,
        course_id: EntityId,
        approved_by: EntityId,
    ) -> DomainResult<ResultApproval>;
    async fn reject_results(
        &self,
        course_id: EntityId,
        rejected_by: EntityId,
        reason: String,
    ) -> DomainResult<ResultApproval>;
    async fn get_student_grades(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<StudentGrade>>;
    async fn get_course_grades(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<Vec<StudentGrade>>;
    async fn generate_transcript(&self, student_id: EntityId) -> DomainResult<Transcript>;
    async fn update_grade(
        &self,
        enrollment_id: EntityId,
        cmd: UpdateGradeCommand,
    ) -> DomainResult<GradeCalculation>;
    async fn get_grade_distribution(&self, course_id: EntityId) -> DomainResult<GradeDistribution>;
    async fn get_class_statistics(
        &self,
        course_id: EntityId,
        semester_id: EntityId,
    ) -> DomainResult<ClassStatistics>;
    async fn export_grades(
        &self,
        course_id: EntityId,
        format: ExportFormat,
    ) -> DomainResult<Vec<u8>>;
    async fn import_grades(
        &self,
        course_id: EntityId,
        data: Vec<u8>,
        format: ExportFormat,
    ) -> DomainResult<u32>;
}

/// Grade Calculation Service
#[async_trait]
pub trait GradeCalculationService: Send + Sync {
    async fn calculate_weighted_grade(
        &self,
        enrollment_id: EntityId,
    ) -> DomainResult<GradeCalculation>;
    async fn recalculate_all_grades(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn validate_grading_scheme(
        &self,
        course_id: EntityId,
    ) -> DomainResult<GradingSchemeValidation>;
}
