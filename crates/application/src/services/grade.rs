//! Grading and Results Services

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

/// Grading Service
#[async_trait]
pub trait GradingService: Send + Sync {
    async fn calculate_course_grade(&self, enrollment_id: EntityId) -> DomainResult<GradeCalculation>;
    async fn publish_grades(&self, course_id: EntityId, lecturer_id: EntityId) -> DomainResult<()>;
    async fn approve_results(&self, course_id: EntityId, approved_by: EntityId) -> DomainResult<ResultApproval>;
    async fn reject_results(&self, course_id: EntityId, rejected_by: EntityId, reason: String) -> DomainResult<ResultApproval>;
    async fn get_student_grades(&self, student_id: EntityId, semester_id: Option<EntityId>) -> DomainResult<Vec<StudentGrade>>;
    async fn get_course_grades(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<Vec<StudentGrade>>;
    async fn generate_transcript(&self, student_id: EntityId) -> DomainResult<Transcript>;
    async fn update_grade(&self, enrollment_id: EntityId, cmd: UpdateGradeCommand) -> DomainResult<GradeCalculation>;
    async fn get_grade_distribution(&self, course_id: EntityId) -> DomainResult<GradeDistribution>;
    async fn get_class_statistics(&self, course_id: EntityId, semester_id: EntityId) -> DomainResult<ClassStatistics>;
    async fn export_grades(&self, course_id: EntityId, format: ExportFormat) -> DomainResult<Vec<u8>>;
    async fn import_grades(&self, course_id: EntityId, data: Vec<u8>, format: ExportFormat) -> DomainResult<u32>;

/// Grade Calculation Service
#[async_trait]
pub trait GradeCalculationService: Send + Sync {
    async fn calculate_weighted_grade(&self, enrollment_id: EntityId) -> DomainResult<GradeCalculation>;
    async fn recalculate_all_grades(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn validate_grading_scheme(&self, course_id: EntityId) -> DomainResult<GradingSchemeValidation>;

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateGradeCommand {
    pub assignment_score: Option<u16>,
    pub examination_score: Option<u16>,
    pub quiz_score: Option<u16>,
    pub override_final_grade: Option<Grade>,
    pub override_reason: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeCalculation {
    pub enrollment_id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub assignment_weight: Percentage,
    pub examination_weight: Percentage,
    pub quiz_weight: Percentage,
    pub assignment_average: Option<f32>,
    pub examination_average: Option<f32>,
    pub quiz_average: Option<f32>,
    pub weighted_total: f32,
    pub letter_grade: GradeLetter,
    pub grade_points: u8,
    pub is_published: bool,
    pub calculated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StudentGrade {
    pub enrollment_id: EntityId,
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub course_id: EntityId,
    pub course_code: String,
    pub course_name: String,
    pub credits: u8,
    pub assignment_score: Option<f32>,
    pub examination_score: Option<f32>,
    pub quiz_score: Option<f32>,
    pub final_score: f32,
    pub letter_grade: GradeLetter,
    pub grade_points: u8,
    pub is_published: bool,
    pub is_approved: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Transcript {
    pub student_id: EntityId,
    pub student_name: String,
    pub registration_number: String,
    pub program_name: String,
    pub entries: Vec<TranscriptEntry>,
    pub cumulative_gpa: f32,
    pub total_credits_earned: u16,
    pub total_credits_attempted: u16,
    pub academic_standing: AcademicStanding,
    pub generated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranscriptEntry {
    pub academic_year: String,
    pub semester: String,
    pub course_code: String,
    pub course_name: String,
    pub credits: u8,
    pub grade: Grade,
    pub grade_points: u8,
    pub is_repeat: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AcademicStanding {
    GoodStanding,
    Probation,
    Suspension,
    Dismissal,
    Graduated,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradeDistribution {
    pub course_id: EntityId,
    pub distribution: HashMap<GradeLetter, u32>,
    pub total_students: u32,
    pub average_gpa: f32,
    pub median_grade: Option<GradeLetter>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClassStatistics {
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub total_students: u32,
    pub average_score: f32,
    pub median_score: f32,
    pub standard_deviation: f32,
    pub pass_rate: f32,
    pub grade_distribution: HashMap<GradeLetter, u32>,
    pub completion_rate: f32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResultApproval {
    pub id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub status: ResultApprovalStatus,
    pub approved_by: Option<EntityId>,
    pub approved_at: Option<DateTime<Utc>>,
    pub rejected_by: Option<EntityId>,
    pub rejected_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ExportFormat {
    CSV,
    Excel,
    PDF,
    JSON,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GradingSchemeValidation {
    pub course_id: EntityId,
    pub is_valid: bool,
    pub total_weight: Percentage,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}