//! Student Service Implementation

use crate::common::{
    CourseEnrollment, EmergencyContact, EnrollmentStatus, EntityId, Gender, Grade, GradeLetter,
    PaginatedResult, Pagination, Percentage, RegistrationNumber, Sort, Student, StudentStatus,
    TimeRange, Transcript, StudentFilters,
    Grade as CommonGrade, Assignment as CommonAssignment,
};
use crate::services::student::{StudentListParams, StudentProgress};
use crate::services::student::*;
use crate::ports::{AssignmentRepository, EnrollmentRepository, GradeRepository, StudentRepository};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::enums::AcademicStanding;
use domain::entities::Student as DomainStudent;
use domain::value_objects::EntityId as DomainEntityId;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use uuid::Uuid;

/// Student Service Implementation
pub struct StudentServiceImpl {
    pool: PgPool,
    student_repo: Arc<dyn StudentRepository>,
    enrollment_repo: Arc<dyn EnrollmentRepository>,
    grade_repo: Arc<dyn GradeRepository>,
    assignment_repo: Arc<dyn AssignmentRepository>,
}

impl StudentServiceImpl {
    pub fn new(
        pool: PgPool,
        student_repo: Arc<dyn StudentRepository>,
        enrollment_repo: Arc<dyn EnrollmentRepository>,
        grade_repo: Arc<dyn GradeRepository>,
        assignment_repo: Arc<dyn AssignmentRepository>,
    ) -> Self {
        Self { pool, student_repo, enrollment_repo, grade_repo, assignment_repo }
    }

    fn map_student(&self, student: DomainStudent) -> Student {
        Student {
            id: student.id,
            user_id: student.user_id,
            registration_number: student.registration_number,
            academic_standing: student.academic_standing,
            program_id: student.program_id,
            semester_id: student.semester_id,
            created_at: student.created_at,
            updated_at: student.updated_at,
            version: student.version,
        }
    }
}

#[async_trait]
impl StudentService for StudentServiceImpl {
    async fn create_student(&self, cmd: CreateStudentCommand) -> DomainResult<Student> {
        let student = DomainStudent {
            id: DomainEntityId::new(),
            user_id: DomainEntityId::from(cmd.user_id),
            registration_number: cmd.registration_number,
            academic_standing: cmd.academic_standing,
            program_id: cmd.program_id.map(|id| DomainEntityId::from(id)),
            semester_id: cmd.semester_id.map(|id| DomainEntityId::from(id)),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        let created = self.student_repo.create(&student).await?;
        Ok(self.map_student(created))
    }

    async fn get_student(&self, id: EntityId) -> DomainResult<Student> {
        let student = self.student_repo
            .get_by_id(DomainEntityId::from(id))
            .await?
            .ok_or(DomainError::NotFound("Student not found".into()))?;
        Ok(self.map_student(student))
    }

    async fn get_student_by_user_id(&self, user_id: EntityId) -> DomainResult<Student> {
        let student = self.student_repo
            .get_by_user_id(DomainEntityId::from(user_id))
            .await?
            .ok_or(DomainError::NotFound("Student not found".into()))?;
        Ok(self.map_student(student))
    }

    async fn get_student_by_registration(
        &self,
        reg_number: &RegistrationNumber,
    ) -> DomainResult<Student> {
        let student = self.student_repo
            .get_by_registration(reg_number)
            .await?
            .ok_or(DomainError::NotFound("Student not found".into()))?;
        Ok(self.map_student(student))
    }

    async fn update_student(
        &self,
        id: EntityId,
        cmd: UpdateStudentCommand,
    ) -> DomainResult<Student> {
        let mut student = self.student_repo
            .get_by_id(DomainEntityId::from(id))
            .await?
            .ok_or(DomainError::NotFound("Student not found".into()))?;

        if let Some(dob) = cmd.date_of_birth {
            // Student doesn't have date_of_birth field in current schema
        }
        if let Some(gender) = cmd.gender {
            // Student doesn't have gender field in current schema
        }
        if let Some(nationality) = cmd.nationality {
            // Student doesn't have nationality field in current schema
        }
        if let Some(address) = cmd.address {
            // Student doesn't have address field in current schema
        }
        if let Some(emergency) = cmd.emergency_contact {
            // Student doesn't have emergency_contact field in current schema
        }
        if let Some(program_id) = cmd.program_id {
            student.program_id = Some(DomainEntityId::from(program_id));
        }
        if let Some(department_id) = cmd.department_id {
            // Student doesn't have department_id field in current schema
        }
        if let Some(advisor_id) = cmd.academic_advisor_id {
            // Student doesn't have academic_advisor_id field in current schema
        }
        if let Some(status) = cmd.current_status {
            student.academic_standing = status.into();
        }

        student.updated_at = Utc::now();
        student.version += 1;

        let updated = self.student_repo.update(&student).await?;
        Ok(self.map_student(updated))
    }

    async fn delete_student(&self, id: EntityId) -> DomainResult<()> {
        self.student_repo.delete(DomainEntityId::from(id)).await
    }

    async fn list_students(
        &self,
        params: StudentListParams,
    ) -> DomainResult<PaginatedResult<Student>> {
        let pagination = Pagination {
            page: params.pagination.page,
            per_page: params.pagination.per_page,
        };

        let students = self.student_repo.list(pagination.page, pagination.per_page).await?;
        let total = self.student_repo.count().await?;

        let mapped: Vec<Student> = students.into_iter().map(|s| self.map_student(s)).collect();

        Ok(PaginatedResult::new(mapped, total, pagination))
    }

    async fn enroll_student(&self, cmd: EnrollStudentCommand) -> DomainResult<CourseEnrollment> {
        // Check if already enrolled
        let exists = self.enrollment_repo
            .check_enrollment_exists(cmd.student_id, cmd.course_id, cmd.semester_id)
            .await?;

        if exists {
            return Err(DomainError::Validation("Student already enrolled in this course".into()));
        }

        let enrollment = CourseEnrollment {
            id: EntityId::new(),
            student_id: cmd.student_id,
            course_id: cmd.course_id,
            semester_id: cmd.semester_id,
            status: EnrollmentStatus::Enrolled,
            enrolled_at: Utc::now(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        self.enrollment_repo.create(&enrollment).await
    }

    async fn drop_student(
        &self,
        enrollment_id: EntityId,
        reason: String,
    ) -> DomainResult<CourseEnrollment> {
        self.enrollment_repo.update_status(enrollment_id, EnrollmentStatus::Dropped).await
    }

    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        self.enrollment_repo.get_student_enrollments(student_id, semester_id).await
    }

    async fn get_student_transcript(&self, student_id: EntityId) -> DomainResult<Transcript> {
        let grades = self.grade_repo.get_student_grades(student_id, None).await?;

        let mut total_credits_earned = 0;
        let mut total_credits_attempted = 0;
        let mut total_quality_points = 0.0;

        for grade in &grades {
            let credits = 3; // Default, would come from course
            total_credits_attempted += credits;

            // Convert letter grade to quality points
            let quality_points = match grade.letter_grade {
                GradeLetter::APlus => 4.0,
                GradeLetter::A => 4.0,
                GradeLetter::AMinus => 3.7,
                GradeLetter::BPlus => 3.3,
                GradeLetter::B => 3.0,
                GradeLetter::BMinus => 2.7,
                GradeLetter::CPlus => 2.3,
                GradeLetter::C => 2.0,
                GradeLetter::CMinus => 1.7,
                GradeLetter::DPlus => 1.3,
                GradeLetter::D => 1.0,
                GradeLetter::DMinus => 0.7,
                GradeLetter::F => 0.0,
            };

            if quality_points > 0.0 {
                total_credits_earned += credits;
            }

            total_quality_points += quality_points * credits as f32;
        }

        let cumulative_gpa = if total_credits_attempted > 0 {
            total_quality_points / total_credits_attempted as f32
        } else {
            0.0
        };

        Ok(Transcript {
            student_id,
            courses: vec![], // Would populate with course details
            cumulative_gpa,
            total_credits_earned,
            total_credits_attempted,
            degree_progress: if total_credits_attempted > 0 {
                total_credits_earned as f32 / total_credits_attempted as f32 * 100.0
            } else {
                0.0
            },
        })
    }

    async fn get_student_progress(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<StudentProgress> {
        let assignments = self.assignment_repo.get_course_assignments(course_id).await?;
        let grades = self.grade_repo.get_student_grades(student_id, Some(course_id)).await?;

        let total_assignments = assignments.len();
        let completed_assignments = grades.iter()
            .filter(|g| g.assignment_id.is_some())
            .count();

        let completed_lessons = 0; // Would query lesson progress
        let total_lessons = 0; // Would query course modules/lessons

        let average_score = if !grades.is_empty() {
            let sum: f32 = grades.iter().map(|g| g.score as f32 / g.max_score as f32 * 100.0).sum();
            sum / grades.len() as f32
        } else {
            0.0
        };

        Ok(StudentProgress {
            student_id,
            course_id,
            completion_percentage: Percentage::new(
                if total_assignments > 0 {
                    (completed_assignments as f32 / total_assignments as f32) * 100.0
                } else {
                    0.0
                }
            ).unwrap_or_default(),
            completed_modules: 0,
            total_modules: 0,
            completed_lessons,
            total_lessons,
            completed_assignments,
            total_assignments,
            average_score: Percentage::new(average_score).unwrap_or_default(),
            last_activity: grades.first().map(|g| g.graded_at),
        })
    }

    async fn update_student_status(
        &self,
        id: EntityId,
        status: StudentStatus,
    ) -> DomainResult<Student> {
        let mut student = self.student_repo
            .get_by_id(DomainEntityId::from(id))
            .await?
            .ok_or(DomainError::NotFound("Student not found".into()))?;

        student.academic_standing = match status.status.as_str() {
            "good_standing" => AcademicStanding::GoodStanding,
            "probation" => AcademicStanding::Probation,
            "suspended" => AcademicStanding::Suspended,
            "dismissed" => AcademicStanding::Dismissed,
            _ => AcademicStanding::GoodStanding,
        };
        student.updated_at = Utc::now();
        student.version += 1;

        let updated = self.student_repo.update(&student).await?;
        Ok(self.map_student(updated))
    }
}