//! Deadline and Scheduling Services

use crate::common::{
    AcademicCalendar, AcademicEvent, Assignment, CalendarEventType, CalendarParams,
    CourseEnrollment, CreateAcademicEventCommand, Deadline, DeadlineExtension,
    DeadlineExtensionStatus, DeadlineFilters, DeadlineInfo, DeadlineListParams, DeadlineType,
    EntityId, Examination, ExtensionFilters, ExtensionListParams, PaginatedResult, Pagination,
    Percentage, Quiz, ReminderSchedule, Sort, TimeRange, UpdateAcademicEventCommand,
};
use async_trait::async_trait;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use domain::errors::{DomainError, DomainResult};
use sqlx::PgPool;
use std::sync::Arc;

/// Deadline Service
#[async_trait]
pub trait DeadlineService: Send + Sync {
    async fn create_deadline(&self, cmd: CreateDeadlineCommand) -> DomainResult<Deadline>;
    async fn get_deadline(&self, id: EntityId) -> DomainResult<Deadline>;
    async fn update_deadline(
        &self,
        id: EntityId,
        cmd: UpdateDeadlineCommand,
    ) -> DomainResult<Deadline>;
    async fn delete_deadline(&self, id: EntityId) -> DomainResult<()>;
    async fn list_deadlines(
        &self,
        params: DeadlineListParams,
    ) -> DomainResult<PaginatedResult<Deadline>>;
    async fn get_upcoming_deadlines(
        &self,
        student_id: EntityId,
        days: u32,
    ) -> DomainResult<Vec<DeadlineInfo>>;
    async fn get_course_deadlines(&self, course_id: EntityId) -> DomainResult<Vec<DeadlineInfo>>;
    async fn request_extension(
        &self,
        cmd: RequestExtensionCommand,
    ) -> DomainResult<DeadlineExtension>;
    async fn approve_extension(
        &self,
        extension_id: EntityId,
        approved_by: EntityId,
    ) -> DomainResult<DeadlineExtension>;
    async fn reject_extension(
        &self,
        extension_id: EntityId,
        rejected_by: EntityId,
        reason: String,
    ) -> DomainResult<DeadlineExtension>;
    async fn get_pending_extensions(
        &self,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<DeadlineExtension>>;
    async fn process_reminders(&self) -> DomainResult<u32>;
    async fn sync_deadlines_from_assignments(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn sync_deadlines_from_examinations(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn sync_deadlines_from_quizzes(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn get_academic_calendar(&self, params: CalendarParams)
        -> DomainResult<AcademicCalendar>;
}

/// Calendar Service
#[async_trait]
pub trait CalendarService: Send + Sync {
    async fn get_student_calendar(
        &self,
        student_id: EntityId,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar>;
    async fn get_lecturer_calendar(
        &self,
        lecturer_id: EntityId,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar>;
    async fn get_course_calendar(
        &self,
        course_id: EntityId,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar>;
    async fn add_academic_event(
        &self,
        cmd: CreateAcademicEventCommand,
    ) -> DomainResult<AcademicEvent>;
    async fn update_academic_event(
        &self,
        id: EntityId,
        cmd: UpdateAcademicEventCommand,
    ) -> DomainResult<AcademicEvent>;
    async fn delete_academic_event(&self, id: EntityId) -> DomainResult<()>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateDeadlineCommand {
    pub title: String,
    pub description: Option<String>,
    pub deadline_type: DeadlineType,
    pub course_id: Option<EntityId>,
    pub assignment_id: Option<EntityId>,
    pub examination_id: Option<EntityId>,
    pub quiz_id: Option<EntityId>,
    pub due_date: DateTime<Utc>,
    pub reminder_schedule: Vec<ReminderSchedule>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateDeadlineCommand {
    pub title: Option<String>,
    pub description: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub reminder_schedule: Option<Vec<ReminderSchedule>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RequestExtensionCommand {
    pub deadline_id: EntityId,
    pub student_id: Option<EntityId>,
    pub course_id: Option<EntityId>,
    pub requested_by: EntityId,
    pub new_due_date: DateTime<Utc>,
    pub reason: String,
}

/// Deadline Service Implementation
pub struct DeadlineServiceImpl {
    deadline_repo: Arc<dyn crate::ports::DeadlineRepository>,
    deadline_extension_repo: Arc<dyn crate::ports::DeadlineExtensionRepository>,
    assignment_repo: Arc<dyn crate::ports::AssignmentRepository>,
    examination_repo: Arc<dyn crate::ports::ExaminationRepository>,
    quiz_repo: Arc<dyn crate::ports::QuizRepository>,
    course_repo: Arc<dyn crate::ports::CourseRepository>,
    student_repo: Arc<dyn crate::ports::StudentRepository>,
    notification_repo: Arc<dyn crate::ports::NotificationRepository>,
    email_service: Arc<dyn crate::ports::EmailService>,
}

impl DeadlineServiceImpl {
    pub fn new(
        deadline_repo: Arc<dyn crate::ports::DeadlineRepository>,
        deadline_extension_repo: Arc<dyn crate::ports::DeadlineExtensionRepository>,
        assignment_repo: Arc<dyn crate::ports::AssignmentRepository>,
        examination_repo: Arc<dyn crate::ports::ExaminationRepository>,
        quiz_repo: Arc<dyn crate::ports::QuizRepository>,
        course_repo: Arc<dyn crate::ports::CourseRepository>,
        student_repo: Arc<dyn crate::ports::StudentRepository>,
        notification_repo: Arc<dyn crate::ports::NotificationRepository>,
        email_service: Arc<dyn crate::ports::EmailService>,
    ) -> Self {
        Self {
            deadline_repo,
            deadline_extension_repo,
            assignment_repo,
            examination_repo,
            quiz_repo,
            course_repo,
            student_repo,
            notification_repo,
            email_service,
        }
    }

    /// Check if a reminder should be sent now
    fn should_send_reminder(
        &self,
        reminder: &ReminderSchedule,
        due_date: DateTime<Utc>,
    ) -> bool {
        if reminder.is_sent {
            return false;
        }
        let reminder_time = due_date - chrono::Duration::minutes(reminder.before_minutes as i64);
        Utc::now() >= reminder_time
    }

    /// Build DeadlineInfo from Deadline with related data
    async fn build_deadline_info(&self, deadline: &Deadline) -> DomainResult<DeadlineInfo> {
        let (title, course_name, deadline_type) = match deadline.deadline_type {
            DeadlineType::Assignment => {
                if let Some(assignment_id) = deadline.assignment_id {
                    if let Some(assignment) = self.assignment_repo.get_by_id(assignment_id).await? {
                        if let Some(course) =
                            self.course_repo.get_by_id(assignment.course_id).await?
                        {
                            (assignment.title, course.name, "Assignment")
                        } else {
                            (assignment.title, "Unknown Course".to_string(), "Assignment")
                        }
                    } else {
                        (
                            "Unknown Assignment".to_string(),
                            "Unknown Course".to_string(),
                            "Assignment",
                        )
                    }
                } else {
                    (
                        "Unknown Assignment".to_string(),
                        "Unknown Course".to_string(),
                        "Assignment",
                    )
                }
            }
            DeadlineType::Examination => {
                if let Some(exam_id) = deadline.examination_id {
                    if let Some(exam) = self.examination_repo.get_by_id(exam_id).await? {
                        if let Some(course) = self.course_repo.get_by_id(exam.course_id).await? {
                            (exam.title, course.name, "Examination")
                        } else {
                            (exam.title, "Unknown Course".to_string(), "Examination")
                        }
                    } else {
                        (
                            "Unknown Examination".to_string(),
                            "Unknown Course".to_string(),
                            "Examination",
                        )
                    }
                } else {
                    (
                        "Unknown Examination".to_string(),
                        "Unknown Course".to_string(),
                        "Examination",
                    )
                }
            }
            DeadlineType::Quiz => {
                if let Some(quiz_id) = deadline.quiz_id {
                    if let Some(quiz) = self.quiz_repo.get_by_id(quiz_id).await? {
                        if let Some(course) = self.course_repo.get_by_id(quiz.course_id).await? {
                            (quiz.title, course.name, "Quiz")
                        } else {
                            (quiz.title, "Unknown Course".to_string(), "Quiz")
                        }
                    } else {
                        (
                            "Unknown Quiz".to_string(),
                            "Unknown Course".to_string(),
                            "Quiz",
                        )
                    }
                } else {
                    (
                        "Unknown Quiz".to_string(),
                        "Unknown Course".to_string(),
                        "Quiz",
                    )
                }
            }
            _ => (deadline.title.clone(), "General".to_string(), "Other"),
        };

        Ok(DeadlineInfo {
            id: deadline.id,
            title,
            description: deadline.description.clone(),
            deadline_type: deadline_type.to_string(),
            course_name,
            due_date: deadline.due_date,
            is_active: deadline.is_active,
            reminder_schedule: deadline.reminder_schedule.clone(),
        })
    }
}

#[async_trait]
impl DeadlineService for DeadlineServiceImpl {
    async fn create_deadline(&self, cmd: CreateDeadlineCommand) -> DomainResult<Deadline> {
        let deadline = Deadline {
            id: EntityId::new(),
            title: cmd.title,
            description: cmd.description,
            deadline_type: cmd.deadline_type,
            course_id: cmd.course_id.unwrap_or_default(),
            assignment_id: cmd.assignment_id,
            examination_id: cmd.examination_id,
            quiz_id: cmd.quiz_id,
            due_date: cmd.due_date,
            available_from: None,
            max_score: None,
            opens_at: None,
            reminder_schedule: Some(cmd.reminder_schedule),
            is_active: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        self.deadline_repo.create(&deadline).await?;
        Ok(deadline)
    }

    async fn get_deadline(&self, id: EntityId) -> DomainResult<Deadline> {
        self.deadline_repo
            .get_by_id(id)
            .await?
            .ok_or(DomainError::NotFound("Deadline not found".into()))
    }

    async fn update_deadline(
        &self,
        id: EntityId,
        cmd: UpdateDeadlineCommand,
    ) -> DomainResult<Deadline> {
        let mut deadline = self.get_deadline(id).await?;

        if let Some(title) = cmd.title {
            deadline.title = title;
        }
        if let Some(description) = cmd.description {
            deadline.description = Some(description);
        }
        if let Some(due_date) = cmd.due_date {
            deadline.due_date = due_date;
            // Reset reminder sent status when due date changes
            if let Some(ref mut schedule) = deadline.reminder_schedule {
                for reminder in schedule {
                    reminder.is_sent = false;
                }
            }
        }
        if let Some(reminder_schedule) = cmd.reminder_schedule {
            deadline.reminder_schedule = Some(reminder_schedule);
        }
        if let Some(is_active) = cmd.is_active {
            deadline.is_active = is_active;
        }

        deadline.updated_at = Utc::now();
        self.deadline_repo.update(&deadline).await?;
        Ok(deadline)
    }

    async fn delete_deadline(&self, id: EntityId) -> DomainResult<()> {
        self.deadline_repo.delete(id).await
    }

    async fn list_deadlines(
        &self,
        params: DeadlineListParams,
    ) -> DomainResult<PaginatedResult<Deadline>> {
        self.deadline_repo.list(params).await
    }

    async fn get_upcoming_deadlines(
        &self,
        student_id: EntityId,
        days: u32,
    ) -> DomainResult<Vec<DeadlineInfo>> {
        // Get student's enrollments
        let enrollments = self
            .student_repo
            .get_student_enrollments(student_id)
            .await?;
        let course_ids: Vec<EntityId> = enrollments.iter().map(|e| e.course_id).collect();

        // Get deadlines for those courses
        let mut all_deadlines = Vec::new();
        for course_id in course_ids {
            let deadlines = self.deadline_repo.get_by_course(course_id).await?;
            for deadline in deadlines {
                if deadline.is_active
                    && deadline.due_date > Utc::now()
                    && deadline.due_date <= Utc::now() + chrono::Duration::days(days as i64)
                {
                    if let Ok(info) = self.build_deadline_info(&deadline).await {
                        all_deadlines.push(info);
                    }
                }
            }
        }

        // Sort by due date
        all_deadlines.sort_by_key(|d| d.due_date);
        Ok(all_deadlines)
    }

    async fn get_course_deadlines(&self, course_id: EntityId) -> DomainResult<Vec<DeadlineInfo>> {
        let deadlines = self.deadline_repo.get_by_course(course_id).await?;
        let mut infos = Vec::new();
        for deadline in deadlines {
            if let Ok(info) = self.build_deadline_info(&deadline).await {
                infos.push(info);
            }
        }
        infos.sort_by_key(|d| d.due_date);
        Ok(infos)
    }

    async fn request_extension(
        &self,
        cmd: RequestExtensionCommand,
    ) -> DomainResult<DeadlineExtension> {
        let deadline = self.get_deadline(cmd.deadline_id).await?;

        let extension = DeadlineExtension {
            id: EntityId::new(),
            deadline_id: cmd.deadline_id,
            student_id: cmd.student_id.unwrap_or_default(),
            course_id: cmd.course_id.unwrap_or_default(),
            requested_by: cmd.requested_by,
            original_due_date: deadline.due_date,
            new_deadline: cmd.new_due_date,
            new_due_date: Some(cmd.new_due_date),
            reason: Some(cmd.reason),
            status: DeadlineExtensionStatus::Pending,
            approved_by: None,
            approved_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        };

        self.deadline_extension_repo.create(&extension).await?;

        // Notify relevant parties
        // TODO: Send notification to instructor/admin

        Ok(extension)
    }

    async fn approve_extension(
        &self,
        extension_id: EntityId,
        approved_by: EntityId,
    ) -> DomainResult<DeadlineExtension> {
        let mut extension = self
            .deadline_extension_repo
            .get_by_id(extension_id)
            .await?
            .ok_or(DomainError::NotFound("Extension not found".into()))?;

        if extension.status != DeadlineExtensionStatus::Pending {
            return Err(DomainError::Validation("Extension is not pending".into()));
        }

        extension.status = DeadlineExtensionStatus::Approved;
        extension.approved_by = Some(approved_by);
        extension.approved_at = Some(Utc::now());
        extension.updated_at = Utc::now();

        // Update the deadline's due date
        let mut deadline = self.get_deadline(extension.deadline_id).await?;
        deadline.due_date = extension.new_deadline;
        deadline.updated_at = Utc::now();
        self.deadline_repo.update(&deadline).await?;

        self.deadline_extension_repo.update(&extension).await?;

        // Notify student
        // TODO: Send notification

        Ok(extension)
    }

    async fn reject_extension(
        &self,
        extension_id: EntityId,
        rejected_by: EntityId,
        reason: String,
    ) -> DomainResult<DeadlineExtension> {
        let mut extension = self
            .deadline_extension_repo
            .get_by_id(extension_id)
            .await?
            .ok_or(DomainError::NotFound("Extension not found".into()))?;

        if extension.status != DeadlineExtensionStatus::Pending {
            return Err(DomainError::Validation("Extension is not pending".into()));
        }

        extension.status = DeadlineExtensionStatus::Rejected;
        extension.approved_by = Some(rejected_by);
        extension.approved_at = Some(Utc::now());
        extension.updated_at = Utc::now();

        self.deadline_extension_repo.update(&extension).await?;

        // Notify student
        // TODO: Send notification

        Ok(extension)
    }

    async fn get_pending_extensions(
        &self,
        course_id: Option<EntityId>,
    ) -> DomainResult<Vec<DeadlineExtension>> {
        self.deadline_extension_repo.get_pending(course_id).await
    }

    async fn process_reminders(&self) -> DomainResult<u32> {
        let deadlines = self
            .deadline_repo
            .get_active_with_unsent_reminders()
            .await?;
        let mut sent_count = 0;

        for deadline in deadlines {
            if !deadline.is_active {
                continue;
            }

            let mut reminder_sent = false;
            if let Some(mut updated_reminders) = deadline.reminder_schedule.clone() {
                for (i, reminder) in updated_reminders.iter_mut().enumerate() {
                    if self.should_send_reminder(reminder, deadline.due_date) {
                        // Send reminder notification
                        // Get students enrolled in the course
                        let course_id = deadline.course_id;
                        let enrollments = self.student_repo.get_by_course(course_id).await?;
                            let student_ids: Vec<EntityId> =
                                enrollments.iter().map(|e| e.id).collect();

                            if !student_ids.is_empty() {
                                // Create notification
                                let notification = domain::entities::Notification {
                                    id: EntityId::new(),
                                    user_id: student_ids[0], // Would send to all in real impl
                                    notification_type: reminder.notification_type.clone(),
                                    title: format!("Reminder: {} due soon", deadline.title),
                                    message: format!(
                                        "{} is due on {}.",
                                        deadline.title,
                                        deadline.due_date.format("%Y-%m-%d %H:%M")
                                    ),
                                    reference_id: Some(deadline.id.to_string()),
                                    reference_type: Some("deadline".to_string()),
                                    is_read: false,
                                    read_at: None,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            };

                                // TODO: Send to all students
                                // self.notification_repo.create(&notification).await?;

                                // Also send email if configured
                                // self.email_service.send_template_email(...).await?;
                            }

                            reminder.is_sent = true;
                        reminder_sent = true;
                        sent_count += 1;
                    }
                }

                if reminder_sent {
                    // Update deadline with sent reminders
                    let mut deadline = deadline;
                    deadline.reminder_schedule = Some(updated_reminders);
                    deadline.updated_at = Utc::now();
                    self.deadline_repo.update(&deadline).await?;
                }
            }
        }

        Ok(sent_count)
    }

    async fn sync_deadlines_from_assignments(&self, course_id: EntityId) -> DomainResult<u32> {
        let assignments = self.assignment_repo.get_by_course(course_id).await?;
        let mut created = 0;

        for assignment in assignments {
            if assignment.due_date > Some(Utc::now()) {
                // Check if deadline already exists
                let existing = self.deadline_repo.get_by_assignment(assignment.id).await?;
                if existing.is_none() {
                    let deadline_id = EntityId::new();
                    let deadline = Deadline {
                        id: deadline_id,
                        title: assignment.title.clone(),
                        description: assignment.description.clone(),
                        deadline_type: DeadlineType::Assignment,
                        course_id: course_id,
                        assignment_id: Some(assignment.id),
                        examination_id: None,
                        quiz_id: None,
                        due_date: assignment.due_date.unwrap_or(Utc::now()),
                        available_from: None,
                        max_score: None,
                        opens_at: None,
                        reminder_schedule: Some(vec![
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: assignment
                                    .due_date
                                    .map_or_else(
                                        || String::new(),
                                        |d| d.format("%Y-%m-%d %H:%M").to_string(),
                                    ),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 24 * 60,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: assignment
                                    .due_date
                                    .map_or_else(
                                        || String::new(),
                                        |d| d.format("%Y-%m-%d %H:%M").to_string(),
                                    ),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 60,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: assignment
                                    .due_date
                                    .map_or_else(
                                        || String::new(),
                                        |d| d.format("%Y-%m-%d %H:%M").to_string(),
                                    ),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 15,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                        ]),
                        is_active: true,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                        version: 1,
                    };
                    self.deadline_repo.create(&deadline).await?;
                    created += 1;
                }
            }
        }

        Ok(created)
    }

    async fn sync_deadlines_from_examinations(&self, course_id: EntityId) -> DomainResult<u32> {
        let examinations = self.examination_repo.get_by_course(course_id).await?;
        let mut created = 0;

        for exam in examinations {
            if exam.start_time > Some(Utc::now()) {
                let existing = self.deadline_repo.get_by_examination(exam.id).await?;
                if existing.is_none() {
                    let deadline_id = EntityId::new();
                    let deadline = Deadline {
                        id: deadline_id,
                        title: exam.title.clone(),
                        description: exam.description.clone(),
                        deadline_type: DeadlineType::Examination,
                        course_id: course_id,
                        assignment_id: None,
                        examination_id: Some(exam.id),
                        quiz_id: None,
                        due_date: exam.start_time.unwrap_or(Utc::now()),
                        available_from: None,
                        max_score: None,
                        opens_at: None,
                        reminder_schedule: Some(vec![
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: exam
                                    .start_time
                                    .map_or_else(
                                        || String::new(),
                                        |d| d.format("%Y-%m-%d %H:%M").to_string(),
                                    ),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 24 * 60,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: exam
                                    .start_time
                                    .map_or_else(
                                        || String::new(),
                                        |d| d.format("%Y-%m-%d %H:%M").to_string(),
                                    ),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 60,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: exam
                                    .start_time
                                    .map_or_else(
                                        || String::new(),
                                        |d| d.format("%Y-%m-%d %H:%M").to_string(),
                                    ),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 15,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                        ]),
                        is_active: true,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                        version: 1,
                    };
                    self.deadline_repo.create(&deadline).await?;
                    created += 1;
                }
            }
        }

        Ok(created)
    }

    async fn sync_deadlines_from_quizzes(&self, course_id: EntityId) -> DomainResult<u32> {
        let quizzes = self.quiz_repo.get_by_course(course_id).await?;
        let mut created = 0;

        for quiz in quizzes {
            if quiz.created_at > Utc::now() {
                let existing = self.deadline_repo.get_by_quiz(quiz.id).await?;
                if existing.is_none() {
                    let deadline_id = EntityId::new();
                    let deadline = Deadline {
                        id: deadline_id,
                        title: quiz.title.clone(),
                        description: quiz.description.clone(),
                        deadline_type: DeadlineType::Quiz,
                        course_id: course_id,
                        assignment_id: None,
                        examination_id: None,
                        quiz_id: Some(quiz.id),
                        due_date: quiz.created_at,
                        available_from: None,
                        max_score: None,
                        opens_at: None,
                        reminder_schedule: Some(vec![
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: quiz
                                    .created_at
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string(),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 24 * 60,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: quiz
                                    .created_at
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string(),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 60,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                            ReminderSchedule {
                                id: EntityId::new(),
                                deadline_id,
                                reminder_time: quiz
                                    .created_at
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string(),
                                notification_type: domain::enums::NotificationType::DeadlineReminder
                                    .to_string(),
                                before_minutes: 15,
                                is_sent: false,
                                created_at: Utc::now(),
                                updated_at: Utc::now(),
                                version: 1,
                            },
                        ]),
                        is_active: true,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                        version: 1,
                    };
                    self.deadline_repo.create(&deadline).await?;
                    created += 1;
                }
            }
        }

        Ok(created)
    }

    async fn get_academic_calendar(
        &self,
        params: CalendarParams,
    ) -> DomainResult<AcademicCalendar> {
        // Get academic events
        let start_date = params.start_date.as_ref().and_then(|s| {
            chrono::DateTime::parse_from_rfc3339(s).ok()
        }).map(|d| d.with_timezone(&Utc)).unwrap_or(Utc::now() - chrono::Duration::days(30));
        let end_date = params.end_date.as_ref().and_then(|s| {
            chrono::DateTime::parse_from_rfc3339(s).ok()
        }).map(|d| d.with_timezone(&Utc)).unwrap_or(Utc::now() + chrono::Duration::days(30));
        let events = self
            .deadline_repo
            .get_academic_events(start_date, end_date)
            .await?;

        // Get course deadlines for the period
        let course_ids: Vec<EntityId> = params.course_id.map(|id| vec![id]).unwrap_or_default();
        let mut deadlines = Vec::new();
        for course_id in course_ids {
            let course_deadlines = self.deadline_repo.get_by_course(course_id).await?;
            for deadline in course_deadlines {
                let due = deadline.due_date;
                let in_range = params.start_date.as_ref().map_or(true, |s| {
                    chrono::DateTime::parse_from_rfc3339(s)
                        .map_or(true, |d| due >= d.with_timezone(&Utc))
                }) && params.end_date.as_ref().map_or(true, |s| {
                    chrono::DateTime::parse_from_rfc3339(s)
                        .map_or(true, |d| due <= d.with_timezone(&Utc))
                });
                if in_range {
                    if let Ok(info) = self.build_deadline_info(&deadline).await {
                        deadlines.push(info);
                    }
                }
            }
        }

        Ok(AcademicCalendar {
            id: EntityId::new(),
            title: "Academic Calendar".to_string(),
            event_type: "calendar".to_string(),
            start_date: params.start_date.unwrap_or_default(),
            end_date: params.end_date.unwrap_or_default(),
            events,
            deadlines,
        })
    }
}
