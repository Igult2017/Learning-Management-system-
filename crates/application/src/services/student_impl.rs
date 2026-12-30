//! Student Service Implementation

use crate::common::{
    CourseEnrollment, EmergencyContact, EnrollmentStatus, EntityId, Gender, Grade, GradeLetter,
    PaginatedResult, Pagination, Percentage, RegistrationNumber, Sort, Student, StudentStatus,
    TimeRange, Transcript, StudentProgress, StudentFilters, StudentListParams,
};
use crate::services::student::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::entities::Student as DomainStudent;
use domain::value_objects::EntityId as DomainEntityId;
use infrastructure::repositories::StudentRepository;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

/// Student Service Implementation
pub struct StudentServiceImpl {
    pool: PgPool,
    student_repo: Arc<dyn StudentRepository>,
}

impl StudentServiceImpl {
    pub fn new(pool: PgPool, student_repo: Arc<dyn StudentRepository>) -> Self {
        Self { pool, student_repo }
    }

    fn map_student(&self, student: DomainStudent) -> Student {
        Student {
            id: EntityId::from(Ulid::from_bytes(student.id.into_bytes())),
            user_id: EntityId::from(Ulid::from_bytes(student.user_id.into_bytes())),
            registration_number: student.registration_number,
            academic_standing: student.academic_standing,
            program_id: student.program_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
            semester_id: student.semester_id.map(|id| EntityId::from(Ulid::from_bytes(id.into_bytes()))),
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
        // This would require enrollment repository
        Err(DomainError::Validation("Enrollment service not available".into()))
    }

    async fn drop_student(
        &self,
        enrollment_id: EntityId,
        reason: String,
    ) -> DomainResult<CourseEnrollment> {
        Err(DomainError::Validation("Not implemented".into()))
    }

    async fn get_student_enrollments(
        &self,
        student_id: EntityId,
        semester_id: Option<EntityId>,
    ) -> DomainResult<Vec<CourseEnrollment>> {
        // TODO: Query from database via enrollment repo
        Ok(vec![])
    }

    async fn get_student_transcript(&self, student_id: EntityId) -> DomainResult<Transcript> {
        // TODO: Query grades and compute transcript
        Ok(Transcript {
            student_id,
            courses: vec![],
            cumulative_gpa: 0.0,
            total_credits_earned: 0,
            total_credits_attempted: 0,
            degree_progress: 0.0,
        })
    }

    async fn get_student_progress(
        &self,
        student_id: EntityId,
        course_id: EntityId,
    ) -> DomainResult<StudentProgress> {
        // TODO: Query from database
        Ok(StudentProgress {
            student_id,
            course_id,
            completion_percentage: Percentage::new(0.0).unwrap(),
            completed_modules: 0,
            total_modules: 0,
            completed_lessons: 0,
            total_lessons: 0,
            completed_assignments: 0,
            total_assignments: 0,
            average_score: Percentage::new(0.0).unwrap(),
            last_activity: None,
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

        student.academic_standing = status.into();
        student.updated_at = Utc::now();
        student.version += 1;

        let updated = self.student_repo.update(&student).await?;
        Ok(self.map_student(updated))
    }
}