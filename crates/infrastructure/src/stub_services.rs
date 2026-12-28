//! Stub service implementations for types referenced by the worker
//! but not yet fully implemented.

use application::services::{
    announcement::AnnouncementService, deadline::DeadlineService,
    grade::GradingService, notification::NotificationService,
};
use domain::{
    entities::*,
    errors::{DomainError, DomainResult},
    value_objects::EntityId,
};
use crate::{
    email::EmailServiceImpl, repositories::*, sms::SmsServiceImpl,
};
use std::sync::Arc;

/// Stub DeadlineService implementation
pub struct DeadlineServiceImpl {
    _deadline_repo: Arc<DeadlineRepositoryImpl>,
    _deadline_extension_repo: Arc<DeadlineExtensionRepositoryImpl>,
    _assignment_repo: Arc<AssignmentRepositoryImpl>,
    _examination_repo: Arc<ExaminationRepositoryImpl>,
    _quiz_repo: Arc<QuizRepositoryImpl>,
    _course_repo: Arc<CourseRepositoryImpl>,
    _student_repo: Arc<StudentRepositoryImpl>,
    _notification_repo: Arc<NotificationRepositoryImpl>,
    _email_service: Arc<EmailServiceImpl>,
}

impl DeadlineServiceImpl {
    pub fn new(
        deadline_repo: Arc<DeadlineRepositoryImpl>,
        deadline_extension_repo: Arc<DeadlineExtensionRepositoryImpl>,
        assignment_repo: Arc<AssignmentRepositoryImpl>,
        examination_repo: Arc<ExaminationRepositoryImpl>,
        quiz_repo: Arc<QuizRepositoryImpl>,
        course_repo: Arc<CourseRepositoryImpl>,
        student_repo: Arc<StudentRepositoryImpl>,
        notification_repo: Arc<NotificationRepositoryImpl>,
        email_service: Arc<EmailServiceImpl>,
    ) -> Self {
        Self {
            _deadline_repo: deadline_repo,
            _deadline_extension_repo: deadline_extension_repo,
            _assignment_repo: assignment_repo,
            _examination_repo: examination_repo,
            _quiz_repo: quiz_repo,
            _course_repo: course_repo,
            _student_repo: student_repo,
            _notification_repo: notification_repo,
            _email_service: email_service,
        }
    }

    pub async fn process_reminders(&self) -> DomainResult<u32> {
        Ok(0)
    }

    pub async fn get_pending_extensions(
        &self,
        _course_id: Option<EntityId>,
    ) -> DomainResult<Vec<DeadlineExtension>> {
        Ok(vec![])
    }
}

/// Stub NotificationService implementation
pub struct NotificationServiceImpl {
    _notification_repo: Arc<NotificationRepositoryImpl>,
    _email_service: Arc<EmailServiceImpl>,
    _sms_service: Arc<SmsServiceImpl>,
}

impl NotificationServiceImpl {
    pub fn new(
        notification_repo: Arc<NotificationRepositoryImpl>,
        email_service: Arc<EmailServiceImpl>,
        sms_service: Arc<SmsServiceImpl>,
    ) -> Self {
        Self {
            _notification_repo: notification_repo,
            _email_service: email_service,
            _sms_service: sms_service,
        }
    }

    pub async fn send_examination_reminders(&self) -> DomainResult<u32> {
        Ok(0)
    }

    pub async fn send_grade_notifications(&self, _student_id: EntityId) -> DomainResult<u32> {
        Ok(0)
    }

    pub async fn send_announcement_notification(
        &self,
        _course_id: EntityId,
    ) -> DomainResult<u32> {
        Ok(0)
    }
}

/// Stub GradingService implementation
pub struct GradingServiceImpl {
    _grade_repo: Arc<GradeRepositoryImpl>,
    _student_repo: Arc<StudentRepositoryImpl>,
    _course_repo: Arc<CourseRepositoryImpl>,
    _assignment_repo: Arc<AssignmentRepositoryImpl>,
    _examination_repo: Arc<ExaminationRepositoryImpl>,
    _quiz_repo: Arc<QuizRepositoryImpl>,
    _notification_service: Arc<NotificationServiceImpl>,
}

impl GradingServiceImpl {
    pub fn new(
        grade_repo: Arc<GradeRepositoryImpl>,
        student_repo: Arc<StudentRepositoryImpl>,
        course_repo: Arc<CourseRepositoryImpl>,
        assignment_repo: Arc<AssignmentRepositoryImpl>,
        examination_repo: Arc<ExaminationRepositoryImpl>,
        quiz_repo: Arc<QuizRepositoryImpl>,
        notification_service: Arc<NotificationServiceImpl>,
    ) -> Self {
        Self {
            _grade_repo: grade_repo,
            _student_repo: student_repo,
            _course_repo: course_repo,
            _assignment_repo: assignment_repo,
            _examination_repo: examination_repo,
            _quiz_repo: quiz_repo,
            _notification_service: notification_service,
        }
    }
}

/// Stub AnnouncementService implementation
pub struct AnnouncementServiceImpl {
    _announcement_repo: Arc<AnnouncementRepositoryImpl>,
    _course_repo: Arc<CourseRepositoryImpl>,
    _student_repo: Arc<StudentRepositoryImpl>,
    _notification_service: Arc<NotificationServiceImpl>,
}

impl AnnouncementServiceImpl {
    pub fn new(
        announcement_repo: Arc<AnnouncementRepositoryImpl>,
        course_repo: Arc<CourseRepositoryImpl>,
        student_repo: Arc<StudentRepositoryImpl>,
        notification_service: Arc<NotificationServiceImpl>,
    ) -> Self {
        Self {
            _announcement_repo: announcement_repo,
            _course_repo: course_repo,
            _student_repo: student_repo,
            _notification_service: notification_service,
        }
    }
}
