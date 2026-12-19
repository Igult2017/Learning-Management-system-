use crate::{enums::*, errors::DomainError, value_objects::*, EntityId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Base entity trait
pub trait Entity {
    fn id(&self) -> EntityId;
    fn created_at(&self) -> DateTime<Utc>;
    fn updated_at(&self) -> DateTime<Utc>;
}

/// Entity with optimistic locking support
pub trait VersionedEntity: Entity {
    fn version(&self) -> i64;
    fn increment_version(&mut self);
}

/// User entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: EntityId,
    pub email: Email,
    pub password_hash: PasswordHash,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<PhoneNumber>,
    pub profile_image: Option<String>,
    pub role: UserRole,
    pub status: UserStatus,
    pub email_verified: bool,
    pub last_login: Option<DateTime<Utc>>,
    pub failed_login_attempts: u32,
    pub locked_until: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl User {
    pub fn new(
        email: Email,
        password_hash: PasswordHash,
        first_name: String,
        last_name: String,
        role: UserRole,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new(),
            email,
            password_hash,
            first_name,
            last_name,
            phone: None,
            profile_image: None,
            role,
            status: UserStatus::Active,
            email_verified: false,
            last_login: None,
            failed_login_attempts: 0,
            locked_until: None,
            created_at: now,
            updated_at: now,
            version: 1,
        }
    }

    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn is_active(&self) -> bool {
        self.status == UserStatus::Active && !self.is_locked()
    }

    pub fn is_locked(&self) -> bool {
        self.locked_until.map_or(false, |until| until > Utc::now())
    }

    pub fn can_login(&self) -> bool {
        self.is_active() && self.email_verified
    }

    pub fn record_failed_login(&mut self) {
        self.failed_login_attempts += 1;
        if self.failed_login_attempts >= 5 {
            self.locked_until = Some(Utc::now() + chrono::Duration::minutes(15));
        }
        self.updated_at = Utc::now();
    }

    pub fn record_successful_login(&mut self) {
        self.failed_login_attempts = 0;
        self.locked_until = None;
        self.last_login = Some(Utc::now());
        self.updated_at = Utc::now();
    }
}

impl Entity for User {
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

impl VersionedEntity for User {
    fn version(&self) -> i64 {
        self.version
    }
    fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Student entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Student {
    pub id: EntityId,
    pub user_id: EntityId,
    pub registration_number: RegistrationNumber,
    pub date_of_birth: chrono::NaiveDate,
    pub gender: Gender,
    pub nationality: String,
    pub address: Option<String>,
    pub emergency_contact: Option<EmergencyContact>,
    pub admission_date: chrono::NaiveDate,
    pub current_status: StudentStatus,
    pub program_id: Option<EntityId>,
    pub department_id: Option<EntityId>,
    pub academic_advisor_id: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergencyContact {
    pub name: String,
    pub relationship: String,
    pub phone: PhoneNumber,
    pub email: Option<Email>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StudentStatus {
    Active,
    OnLeave,
    Graduated,
    Withdrawn,
    Suspended,
    Expelled,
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
        1 // Will be set from DB
    }
    fn increment_version(&mut self) {
        // Version managed by DB
    }
}

/// Lecturer entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lecturer {
    pub id: EntityId,
    pub user_id: EntityId,
    pub employee_number: EmployeeNumber,
    pub title: AcademicTitle,
    pub specialization: Vec<String>,
    pub qualification: String,
    pub department_id: EntityId,
    pub hire_date: chrono::NaiveDate,
    pub employment_status: EmploymentStatus,
    pub office_location: Option<String>,
    pub office_hours: Option<OfficeHours>,
    pub max_course_load: u8,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcademicTitle {
    Professor,
    AssociateProfessor,
    SeniorLecturer,
    Lecturer,
    AssistantLecturer,
    TeachingAssistant,
    GraduateAssistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmploymentStatus {
    FullTime,
    PartTime,
    Contract,
    Adjunct,
    Visiting,
    OnLeave,
    Retired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfficeHours {
    pub schedule: Vec<OfficeHourEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfficeHourEntry {
    pub day_of_week: WeekDay,
    pub start_time: chrono::NaiveTime,
    pub end_time: chrono::NaiveTime,
    pub location: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeekDay {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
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

/// Faculty entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faculty {
    pub id: EntityId,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub dean_id: Option<EntityId>,
    pub established_date: chrono::NaiveDate,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

/// Department entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Department {
    pub id: EntityId,
    pub faculty_id: EntityId,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub head_id: Option<EntityId>,
    pub established_date: chrono::NaiveDate,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

/// Academic Program entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub id: EntityId,
    pub department_id: EntityId,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub degree_type: DegreeType,
    pub duration_years: u8,
    pub total_credits: u16,
    pub admission_requirements: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DegreeType {
    Certificate,
    Diploma,
    Bachelor,
    PostgraduateDiploma,
    Master,
    PhD,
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

/// Academic Year entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicYear {
    pub id: EntityId,
    pub name: String,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    pub status: AcademicYearStatus,
    pub registration_start: chrono::NaiveDate,
    pub registration_end: chrono::NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl AcademicYear {
    pub fn is_current(&self) -> bool {
        self.status == AcademicYearStatus::Current
    }

    pub fn is_registration_open(&self) -> bool {
        let today = Utc::now().date_naive();
        today >= self.registration_start && today <= self.registration_end
    }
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

/// Semester entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Semester {
    pub id: EntityId,
    pub academic_year_id: EntityId,
    pub semester_type: SemesterType,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    pub registration_start: chrono::NaiveDate,
    pub registration_end: chrono::NaiveDate,
    pub exam_start: chrono::NaiveDate,
    pub exam_end: chrono::NaiveDate,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

/// Course entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: EntityId,
    pub program_id: EntityId,
    pub code: CourseCode,
    pub name: String,
    pub description: Option<String>,
    pub credits: CreditHours,
    pub course_type: CourseType,
    pub level: CourseLevel,
    pub prerequisites: Vec<EntityId>,
    pub objectives: Vec<String>,
    pub learning_outcomes: Vec<String>,
    pub syllabus: Option<String>,
    pub status: CourseStatus,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CourseType {
    Core,
    Elective,
    Foundation,
    Specialization,
    Research,
    Internship,
    Thesis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CourseLevel {
    Level100,
    Level200,
    Level300,
    Level400,
    Level500,
    Level600,
    Level700,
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
        1
    }
    fn increment_version(&mut self) {}
}

/// Course Prerequisite entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoursePrerequisite {
    pub course_id: EntityId,
    pub prerequisite_id: EntityId,
    pub is_mandatory: bool,
    pub minimum_grade: Option<Grade>,
}

/// Course Enrollment entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseEnrollment {
    pub id: EntityId,
    pub student_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub status: EnrollmentStatus,
    pub enrolled_at: DateTime<Utc>,
    pub dropped_at: Option<DateTime<Utc>>,
    pub final_grade: Option<Grade>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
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

/// Lecturer Course Assignment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LecturerCourseAssignment {
    pub id: EntityId,
    pub lecturer_id: EntityId,
    pub course_id: EntityId,
    pub semester_id: EntityId,
    pub role: AssignmentRole,
    pub assigned_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssignmentRole {
    Primary,
    CoLecturer,
    TeachingAssistant,
    GuestLecturer,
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

/// Course Module entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseModule {
    pub id: EntityId,
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub order: u16,
    pub release_date: Option<DateTime<Utc>>,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for CourseModule {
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

/// Lesson entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: EntityId,
    pub module_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: u16,
    pub duration_minutes: Option<u16>,
    pub release_date: Option<DateTime<Utc>>,
    pub is_published: bool,
    pub requires_completion: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Lesson {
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

/// Learning Material entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningMaterial {
    pub id: EntityId,
    pub lesson_id: Option<EntityId>,
    pub course_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub material_type: MaterialType,
    pub file_url: Option<String>,
    pub external_url: Option<String>,
    pub file_size: Option<u64>,
    pub mime_type: Option<String>,
    pub is_downloadable: bool,
    pub order: u16,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialType {
    Document,
    Video,
    Audio,
    Presentation,
    Spreadsheet,
    Image,
    Link,
    Archive,
    Other,
}

impl Entity for LearningMaterial {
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

/// Lesson Progress entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonProgress {
    pub id: EntityId,
    pub student_id: EntityId,
    pub lesson_id: EntityId,
    pub is_completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub time_spent_minutes: u32,
    pub last_position: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for LessonProgress {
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

/// Course Announcement entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseAnnouncement {
    pub id: EntityId,
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: String,
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for CourseAnnouncement {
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

/// Assignment entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assignment {
    pub id: EntityId,
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: String,
    pub instructions: Option<String>,
    pub max_score: u16,
    pub weight: Percentage,
    pub status: AssignmentStatus,
    pub release_date: DateTime<Utc>,
    pub due_date: DateTime<Utc>,
    pub late_deadline: Option<DateTime<Utc>>,
    pub grace_period_minutes: u32,
    pub late_penalty_per_day: Percentage,
    pub allowed_file_types: Vec<String>,
    pub max_file_size_mb: u32,
    pub max_submission_attempts: u8,
    pub allow_resubmission: bool,
    pub resubmission_deadline: Option<DateTime<Utc>>,
    pub plagiarism_check: bool,
    pub grade_publish_date: Option<DateTime<Utc>>,
    pub is_group_assignment: bool,
    pub max_group_size: u8,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Assignment {
    pub fn is_open(&self) -> bool {
        let now = Utc::now();
        now >= self.release_date && now <= self.due_date
    }

    pub fn is_late(&self, submitted_at: DateTime<Utc>) -> bool {
        submitted_at > self.due_date
    }

    pub fn effective_deadline(&self) -> DateTime<Utc> {
        self.late_deadline.unwrap_or(self.due_date)
    }
}

impl Entity for Assignment {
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

impl VersionedEntity for Assignment {
    fn version(&self) -> i64 {
        1
    }
    fn increment_version(&mut self) {}
}

/// Assignment Attachment entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentAttachment {
    pub id: EntityId,
    pub assignment_id: EntityId,
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
    pub uploaded_by: EntityId,
    pub created_at: DateTime<Utc>,
}

impl Entity for AssignmentAttachment {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Assignment Submission entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentSubmission {
    pub id: EntityId,
    pub assignment_id: EntityId,
    pub student_id: EntityId,
    pub group_id: Option<EntityId>,
    pub status: SubmissionStatus,
    pub content: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub attempt_number: u8,
    pub is_late: bool,
    pub late_minutes: u32,
    pub graded_at: Option<DateTime<Utc>>,
    pub graded_by: Option<EntityId>,
    pub score: Option<u16>,
    pub feedback: Option<String>,
    pub plagiarism_score: Option<f32>,
    pub idempotency_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for AssignmentSubmission {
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

impl VersionedEntity for AssignmentSubmission {
    fn version(&self) -> i64 {
        1
    }
    fn increment_version(&mut self) {}
}

/// Submission File entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmissionFile {
    pub id: EntityId,
    pub submission_id: EntityId,
    pub file_name: String,
    pub file_url: String,
    pub file_size: u64,
    pub mime_type: String,
    pub created_at: DateTime<Utc>,
}

impl Entity for SubmissionFile {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Examination entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Examination {
    pub id: EntityId,
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub max_score: u16,
    pub weight: Percentage,
    pub status: ExaminationStatus,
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Examination {
    pub fn is_available(&self) -> bool {
        let now = Utc::now();
        now >= self.available_from
            && now <= self.available_until
            && self.status == ExaminationStatus::Active
    }

    pub fn is_overdue(&self) -> bool {
        Utc::now() > self.available_until
    }
}

impl Entity for Examination {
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

impl VersionedEntity for Examination {
    fn version(&self) -> i64 {
        1
    }
    fn increment_version(&mut self) {}
}

/// Examination Question entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationQuestion {
    pub id: EntityId,
    pub examination_id: EntityId,
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOption>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub order: u16,
    pub explanation: Option<String>,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionOption {
    pub id: EntityId,
    pub text: String,
    pub is_correct: bool,
    pub order: u16,
}

impl Entity for ExaminationQuestion {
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

/// Examination Attempt entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExaminationAttempt {
    pub id: EntityId,
    pub examination_id: EntityId,
    pub student_id: EntityId,
    pub status: AttemptStatus,
    pub started_at: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub time_remaining_seconds: Option<u32>,
    pub score: Option<u16>,
    pub is_graded: bool,
    pub graded_at: Option<DateTime<Utc>>,
    pub graded_by: Option<EntityId>,
    pub feedback: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ExaminationAttempt {
    pub fn is_expired(&self) -> bool {
        let elapsed = Utc::now() - self.started_at;
        elapsed.num_minutes() > 180 // Default 3 hours max
    }
}

impl Entity for ExaminationAttempt {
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

/// Student Answer entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentAnswer {
    pub id: EntityId,
    pub attempt_id: EntityId,
    pub question_id: EntityId,
    pub answer_text: Option<String>,
    pub selected_options: Vec<EntityId>,
    pub matched_pairs: Vec<MatchedPair>,
    pub is_correct: Option<bool>,
    pub points_earned: Option<u16>,
    pub graded_at: Option<DateTime<Utc>>,
    pub graded_by: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedPair {
    pub left_id: EntityId,
    pub right_id: EntityId,
}

impl Entity for StudentAnswer {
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

/// Quiz entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quiz {
    pub id: EntityId,
    pub course_id: EntityId,
    pub lecturer_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    pub status: QuizStatus,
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

impl Entity for Quiz {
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

impl VersionedEntity for Quiz {
    fn version(&self) -> i64 {
        1
    }
    fn increment_version(&mut self) {}
}

/// Quiz Question entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizQuestion {
    pub id: EntityId,
    pub quiz_id: EntityId,
    pub question_text: String,
    pub question_type: QuestionType,
    pub options: Vec<QuestionOption>,
    pub correct_answer: Option<String>,
    pub points: u16,
    pub order: u16,
    pub explanation: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for QuizQuestion {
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

/// Quiz Attempt entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizAttempt {
    pub id: EntityId,
    pub quiz_id: EntityId,
    pub student_id: EntityId,
    pub attempt_number: u8,
    pub status: AttemptStatus,
    pub started_at: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub score: Option<u16>,
    pub is_graded: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for QuizAttempt {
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

/// Quiz Answer entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizAnswer {
    pub id: EntityId,
    pub attempt_id: EntityId,
    pub question_id: EntityId,
    pub answer_text: Option<String>,
    pub selected_options: Vec<EntityId>,
    pub is_correct: Option<bool>,
    pub points_earned: Option<u16>,
    pub created_at: DateTime<Utc>,
}

impl Entity for QuizAnswer {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Deadline entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deadline {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub deadline_type: DeadlineType,
    pub course_id: Option<EntityId>,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub due_date: DateTime<Utc>,
    pub reminder_schedule: Vec<ReminderSchedule>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeadlineType {
    Assignment,
    Examination,
    Quiz,
    Registration,
    Payment,
    DocumentSubmission,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderSchedule {
    pub before_minutes: u32,
    pub notification_type: NotificationType,
    pub is_sent: bool,
}

impl Entity for Deadline {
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

impl VersionedEntity for Deadline {
    fn version(&self) -> i64 {
        1
    }
    fn increment_version(&mut self) {}
}

/// Deadline Extension entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeadlineExtension {
    pub id: EntityId,
    pub deadline_id: EntityId,
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub requested_by: EntityId,
    pub approved_by: Option<EntityId>,
    pub original_due_date: DateTime<Utc>,
    pub new_due_date: DateTime<Utc>,
    pub reason: String,
    pub status: DeadlineExtensionStatus,
    pub approved_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for DeadlineExtension {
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

/// Attendance Record entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecord {
    pub id: EntityId,
    pub course_id: EntityId,
    pub student_id: EntityId,
    pub session_date: chrono::NaiveDate,
    pub session_time: chrono::NaiveTime,
    pub status: AttendanceStatus,
    pub recorded_by: EntityId,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for AttendanceRecord {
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

/// Notification entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: EntityId,
    pub user_id: EntityId,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_read: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl Entity for Notification {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Fee Structure entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeStructure {
    pub id: EntityId,
    pub program_id: EntityId,
    pub academic_year_id: EntityId,
    pub fee_type: FeeType,
    pub amount: Money,
    pub due_date: chrono::NaiveDate,
    pub is_mandatory: bool,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for FeeStructure {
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

/// Student Account entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentAccount {
    pub id: EntityId,
    pub student_id: EntityId,
    pub balance: Money,
    pub total_charged: Money,
    pub total_paid: Money,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for StudentAccount {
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

/// Invoice entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: EntityId,
    pub student_id: EntityId,
    pub fee_structure_id: EntityId,
    pub amount: Money,
    pub due_date: chrono::NaiveDate,
    pub status: PaymentStatus,
    pub invoice_number: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for Invoice {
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

/// Payment entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
    pub id: EntityId,
    pub invoice_id: EntityId,
    pub student_id: EntityId,
    pub amount: Money,
    pub payment_method: PaymentMethod,
    pub transaction_id: Option<String>,
    pub status: PaymentStatus,
    pub paid_at: Option<DateTime<Utc>>,
    pub receipt_number: Option<String>,
    pub idempotency_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentMethod {
    Cash,
    BankTransfer,
    MobileMoney,
    Card,
    Cheque,
    Other,
}

impl Entity for Payment {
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

impl VersionedEntity for Payment {
    fn version(&self) -> i64 {
        1
    }
    fn increment_version(&mut self) {}
}

/// Receipt entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub id: EntityId,
    pub payment_id: EntityId,
    pub receipt_number: String,
    pub issued_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl Entity for Receipt {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Audit Log entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: EntityId,
    pub user_id: Option<EntityId>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<EntityId>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl Entity for AuditLog {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Academic Event entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicEvent {
    pub id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub event_type: CalendarEventType,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub is_all_day: bool,
    pub course_id: Option<EntityId>,
    pub course_name: Option<String>,
    pub location: Option<String>,
    pub color: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for AcademicEvent {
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

/// Bank Question entity (for question bank)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankQuestion {
    pub id: EntityId,
    pub question_type: QuestionType,
    pub question_text: String,
    pub options: Option<Vec<QuestionOption>>,
    pub correct_answer: serde_json::Value,
    pub points: f32,
    pub difficulty: QuestionDifficulty,
    pub tags: Vec<String>,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for BankQuestion {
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

/// Question Difficulty
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestionDifficulty {
    Easy,
    Medium,
    Hard,
}

/// Discussion Thread entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionThread {
    pub id: EntityId,
    pub course_id: EntityId,
    pub author_id: EntityId,
    pub title: String,
    pub content: String,
    pub is_pinned: bool,
    pub is_locked: bool,
    pub is_anonymous_allowed: bool,
    pub view_count: u32,
    pub reply_count: u32,
    pub last_post_at: Option<DateTime<Utc>>,
    pub last_post_by: Option<EntityId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for DiscussionThread {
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

/// Discussion Post entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionPost {
    pub id: EntityId,
    pub thread_id: EntityId,
    pub author_id: EntityId,
    pub content: String,
    pub parent_id: Option<EntityId>,
    pub is_solution: bool,
    pub is_edited: bool,
    pub edited_at: Option<DateTime<Utc>>,
    pub like_count: u32,
    pub reply_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity for DiscussionPost {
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

/// Discussion Reaction entity (likes, helpful, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscussionReaction {
    pub id: EntityId,
    pub post_id: EntityId,
    pub user_id: EntityId,
    pub reaction_type: ReactionType,
    pub created_at: DateTime<Utc>,
}

impl Entity for DiscussionReaction {
    fn id(&self) -> EntityId {
        self.id
    }
    fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
    fn updated_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

/// Reaction types for discussion posts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReactionType {
    Like,
    Helpful,
    Insightful,
    Confused,
    Disagree,
}
