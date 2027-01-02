//! Academic entities - students, courses, departments, faculty, programs

use crate::{
    enums::{AcademicStanding, ApplicationStatus, DegreeType, EnrollmentStatus, EnrollmentType},
    traits::{Entity, VersionedEntity},
    value_objects::EntityId,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Student entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Student {
    pub id: EntityId,
    pub user_id: EntityId,
    pub registration_number: String,
    pub academic_standing: AcademicStanding,
    pub program_id: Option<EntityId>,
    pub semester_id: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Student {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Student {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Course entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: EntityId,
    pub code: String,
    pub name: String,
    pub title: String,
    pub description: Option<String>,
    pub credits: u8,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Course {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Course {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Department entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Department {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub head_id: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Department {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Department {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Faculty entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faculty {
    pub id: EntityId,
    pub user_id: EntityId,
    pub employee_number: String,
    pub department_id: Option<EntityId>,
    pub academic_title: Option<String>,
    pub employment_status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Faculty {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Faculty {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Program entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub degree_type: DegreeType,
    pub department_id: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Program {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Program {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// AcademicYear entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicYear {
    pub id: EntityId,
    pub name: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for AcademicYear {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for AcademicYear {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Semester entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Semester {
    pub id: EntityId,
    pub name: String,
    pub academic_year_id: EntityId,
    pub semester_type: String,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Semester {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Semester {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Lecturer entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lecturer {
    pub id: EntityId,
    pub user_id: EntityId,
    pub employee_number: String,
    pub department_id: Option<EntityId>,
    pub academic_title: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Lecturer {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for Lecturer {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseEnrollment entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseEnrollment {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub status: EnrollmentStatus,
    pub enrolled_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseEnrollment {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseEnrollment {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CoursePrerequisite entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoursePrerequisite {
    pub id: EntityId,
    pub course_id: EntityId,
    pub prerequisite_course_id: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CoursePrerequisite {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CoursePrerequisite {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// LecturerCourseAssignment entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerCourseAssignment {
    pub id: EntityId,
    pub lecturer_id: EntityId,
    pub course_id: EntityId,
    pub role: crate::enums::AssignmentRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for LecturerCourseAssignment {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}
impl VersionedEntity for LecturerCourseAssignment {
    fn version(&self) -> i64 {
        self.version
    }

    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseApplication entity - a student's request to join a course
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseApplication {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: Option<EntityId>,
    pub enrollment_type: EnrollmentType,
    pub status: ApplicationStatus,
    pub personal_details: Option<String>,
    pub required_documents: Option<String>,
    pub applied_at: DateTime<Utc>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<EntityId>,
    pub rejection_reason: Option<String>,
    pub payment_reference: Option<String>,
    pub payment_deadline: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseApplication {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseApplication {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// ApplicationDocument entity - uploaded supporting documents for an application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationDocument {
    pub id: EntityId,
    pub application_id: EntityId,
    pub document_type: String,
    pub document_name: String,
    pub file_url: String,
    pub uploaded_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for ApplicationDocument {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for ApplicationDocument {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// EligibilityRule entity - automated admission rules for a course
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EligibilityRule {
    pub id: EntityId,
    pub course_id: EntityId,
    pub rule_type: String,
    pub rule_value: String,
    pub is_required: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for EligibilityRule {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for EligibilityRule {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseRequirement entity - admission requirements configured per course
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseRequirement {
    pub id: EntityId,
    pub course_id: EntityId,
    pub requirement_type: String,
    pub requirement_value: String,
    pub is_mandatory: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseRequirement {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseRequirement {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseTemplate entity - allows instructors to create course templates with weekly structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseTemplate {
    pub id: EntityId,
    pub course_id: EntityId,
    pub name: String,
    pub description: Option<String>,
    pub total_weeks: u8,
    pub is_active: bool,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseTemplate {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseTemplate {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseWeek entity - represents a week in a course template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseWeek {
    pub id: EntityId,
    pub template_id: EntityId,
    pub week_number: u8,
    pub title: String,
    pub description: Option<String>,
    pub learning_objectives: Option<String>,
    pub auto_open_date: Option<DateTime<Utc>>,
    pub auto_close_date: Option<DateTime<Utc>>,
    pub is_published: bool,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseWeek {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseWeek {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseWeekAssignment entity - links assignments to specific weeks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseWeekAssignment {
    pub id: EntityId,
    pub week_id: EntityId,
    pub assignment_id: EntityId,
    pub is_required: bool,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseWeekAssignment {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseWeekAssignment {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// CourseWeekDiscussion entity - links discussions to specific weeks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseWeekDiscussion {
    pub id: EntityId,
    pub week_id: EntityId,
    pub discussion_thread_id: EntityId,
    pub is_required: bool,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for CourseWeekDiscussion {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }
}

impl VersionedEntity for CourseWeekDiscussion {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}
