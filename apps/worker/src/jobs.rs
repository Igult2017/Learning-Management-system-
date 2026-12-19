//! Background Job Definitions

use application::services::{
    announcement::AnnouncementService, deadline::DeadlineService, grade::GradingService,
    notification::NotificationService,
};
use chrono::{Duration as ChronoDuration, Utc};
use domain::errors::{DomainError, DomainResult};
use std::sync::Arc;
use tokio::time::{interval, Duration, Instant};
use tracing::{debug, error, info, warn};

/// Trait for background jobs
#[async_trait::async_trait]
pub trait BackgroundJob: Send + Sync {
    fn name(&self) -> &'static str;
    fn interval(&self) -> Duration;
    async fn run_once(&self) -> DomainResult<u32>;
    async fn run(&self) {
        let mut interval = interval(self.interval());
        info!(
            "Starting job: {} (interval: {:?})",
            self.name(),
            self.interval()
        );

        // Run immediately on startup
        match self.run_once().await {
            Ok(count) => info!("{} initial run: {} items processed", self.name(), count),
            Err(e) => error!("{} initial run failed: {}", self.name(), e),
        }

        loop {
            interval.tick().await;
            let start = Instant::now();
            match self.run_once().await {
                Ok(count) => {
                    let elapsed = start.elapsed();
                    debug!(
                        "{} completed in {:?}: {} items processed",
                        self.name(),
                        elapsed,
                        count
                    );
                }
                Err(e) => {
                    error!("{} failed: {}", self.name(), e);
                    // Continue running despite errors
                }
            }
        }
    }
}

/// Deadline Reminder Job - runs every 5 minutes
pub struct DeadlineReminderJob {
    deadline_service: Arc<dyn DeadlineService>,
    notification_service: Arc<dyn NotificationService>,
}

impl DeadlineReminderJob {
    pub fn new(
        deadline_service: Arc<dyn DeadlineService>,
        notification_service: Arc<dyn NotificationService>,
    ) -> Self {
        Self {
            deadline_service,
            notification_service,
        }
    }
}

#[async_trait::async_trait]
impl BackgroundJob for DeadlineReminderJob {
    fn name(&self) -> &'static str {
        "DeadlineReminderJob"
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(5 * 60) // 5 minutes
    }

    async fn run_once(&self) -> DomainResult<u32> {
        let start = Instant::now();
        info!("Processing deadline reminders...");

        // Process reminders - returns count of reminders sent
        let count = self.deadline_service.process_reminders().await?;

        let elapsed = start.elapsed();
        info!(
            "Deadline reminders processed in {:?}: {} sent",
            elapsed, count
        );

        Ok(count)
    }
}

/// Examination Reminder Job - runs every 15 minutes
pub struct ExaminationReminderJob {
    deadline_service: Arc<dyn DeadlineService>,
    notification_service: Arc<dyn NotificationService>,
}

impl ExaminationReminderJob {
    pub fn new(
        deadline_service: Arc<dyn DeadlineService>,
        notification_service: Arc<dyn NotificationService>,
    ) -> Self {
        Self {
            deadline_service,
            notification_service,
        }
    }
}

#[async_trait::async_trait]
impl BackgroundJob for ExaminationReminderJob {
    fn name(&self) -> &'static str {
        "ExaminationReminderJob"
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(15 * 60) // 15 minutes
    }

    async fn run_once(&self) -> DomainResult<u32> {
        let start = Instant::now();
        info!("Processing examination reminders...");

        let count = self
            .notification_service
            .send_examination_reminders()
            .await?;

        let elapsed = start.elapsed();
        info!(
            "Examination reminders processed in {:?}: {} sent",
            elapsed, count
        );

        Ok(count)
    }
}

/// Grade Notification Job - runs every hour
pub struct GradeNotificationJob {
    grade_service: Arc<dyn GradingService>,
    notification_service: Arc<dyn NotificationService>,
}

impl GradeNotificationJob {
    pub fn new(
        grade_service: Arc<dyn GradingService>,
        notification_service: Arc<dyn NotificationService>,
    ) -> Self {
        Self {
            grade_service,
            notification_service,
        }
    }
}

#[async_trait::async_trait]
impl BackgroundJob for GradeNotificationJob {
    fn name(&self) -> &'static str {
        "GradeNotificationJob"
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(60 * 60) // 1 hour
    }

    async fn run_once(&self) -> DomainResult<u32> {
        let start = Instant::now();
        info!("Processing grade notifications...");

        // Get all courses that need grade notifications
        // This would typically query for recently graded assignments/exams
        let count = self
            .notification_service
            .send_grade_notifications(domain::value_objects::EntityId::new())
            .await?;

        let elapsed = start.elapsed();
        info!(
            "Grade notifications processed in {:?}: {} sent",
            elapsed, count
        );

        Ok(count)
    }
}

/// Announcement Notification Job - runs every 30 minutes
pub struct AnnouncementNotificationJob {
    announcement_service: Arc<dyn AnnouncementService>,
    notification_service: Arc<dyn NotificationService>,
}

impl AnnouncementNotificationJob {
    pub fn new(
        announcement_service: Arc<dyn AnnouncementService>,
        notification_service: Arc<dyn NotificationService>,
    ) -> Self {
        Self {
            announcement_service,
            notification_service,
        }
    }
}

#[async_trait::async_trait]
impl BackgroundJob for AnnouncementNotificationJob {
    fn name(&self) -> &'static str {
        "AnnouncementNotificationJob"
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(30 * 60) // 30 minutes
    }

    async fn run_once(&self) -> DomainResult<u32> {
        let start = Instant::now();
        info!("Processing announcement notifications...");

        // Get recent announcements and send notifications
        let count = self
            .notification_service
            .send_announcement_notification(domain::value_objects::EntityId::new())
            .await?;

        let elapsed = start.elapsed();
        info!(
            "Announcement notifications processed in {:?}: {} sent",
            elapsed, count
        );

        Ok(count)
    }
}

/// Extension Expiry Job - runs every hour
pub struct ExtensionExpiryJob {
    deadline_service: Arc<dyn DeadlineService>,
    notification_service: Arc<dyn NotificationService>,
}

impl ExtensionExpiryJob {
    pub fn new(
        deadline_service: Arc<dyn DeadlineService>,
        notification_service: Arc<dyn NotificationService>,
    ) -> Self {
        Self {
            deadline_service,
            notification_service,
        }
    }
}

#[async_trait::async_trait]
impl BackgroundJob for ExtensionExpiryJob {
    fn name(&self) -> &'static str {
        "ExtensionExpiryJob"
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(60 * 60) // 1 hour
    }

    async fn run_once(&self) -> DomainResult<u32> {
        let start = Instant::now();
        info!("Checking for expired deadline extensions...");

        // Get pending extensions that have expired
        let expired_extensions = self.deadline_service.get_pending_extensions(None).await?;
        let mut count = 0;

        for extension in expired_extensions {
            if extension.new_due_date < Utc::now()
                && extension.status == domain::enums::DeadlineExtensionStatus::Pending
            {
                // Mark as expired
                // This would require an update method on the service
                count += 1;
                debug!("Extension {} expired", extension.id);
            }
        }

        let elapsed = start.elapsed();
        info!(
            "Extension expiry check completed in {:?}: {} expired",
            elapsed, count
        );

        Ok(count)
    }
}

/// Notification Cleanup Job - runs daily
pub struct NotificationCleanupJob {
    notification_repo: Arc<dyn application::ports::NotificationRepository>,
}

impl NotificationCleanupJob {
    pub fn new(notification_repo: Arc<dyn application::ports::NotificationRepository>) -> Self {
        Self { notification_repo }
    }
}

#[async_trait::async_trait]
impl BackgroundJob for NotificationCleanupJob {
    fn name(&self) -> &'static str {
        "NotificationCleanupJob"
    }

    fn interval(&self) -> Duration {
        Duration::from_secs(24 * 60 * 60) // 24 hours
    }

    async fn run_once(&self) -> DomainResult<u32> {
        let start = Instant::now();
        info!("Cleaning up old notifications...");

        // Delete notifications older than 90 days that are read
        // This would require a custom query on the repository
        let deleted_count = 0; // Placeholder - would implement actual cleanup

        let elapsed = start.elapsed();
        info!(
            "Notification cleanup completed in {:?}: {} deleted",
            elapsed, deleted_count
        );

        Ok(deleted_count)
    }
}
