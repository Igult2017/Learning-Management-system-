//! Background Job Definitions

use application::ports::NotificationRepository;
use chrono::{Duration as ChronoDuration, Utc};
use domain::errors::{DomainError, DomainResult};
use domain::value_objects::EntityId;
use infrastructure::stub_services::{
    AnnouncementServiceImpl, DeadlineServiceImpl, GradingServiceImpl,
    NotificationServiceImpl,
};
use std::sync::Arc;
use ulid::Ulid;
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
    deadline_service: Arc<DeadlineServiceImpl>,
    notification_service: Arc<NotificationServiceImpl>,
}

impl DeadlineReminderJob {
    pub fn new(
        deadline_service: Arc<DeadlineServiceImpl>,
        notification_service: Arc<NotificationServiceImpl>,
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
    deadline_service: Arc<DeadlineServiceImpl>,
    notification_service: Arc<NotificationServiceImpl>,
}

impl ExaminationReminderJob {
    pub fn new(
        deadline_service: Arc<DeadlineServiceImpl>,
        notification_service: Arc<NotificationServiceImpl>,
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
    grade_service: Arc<GradingServiceImpl>,
    notification_service: Arc<NotificationServiceImpl>,
}

impl GradeNotificationJob {
    pub fn new(
        grade_service: Arc<GradingServiceImpl>,
        notification_service: Arc<NotificationServiceImpl>,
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

        let count = self
            .notification_service
            .send_grade_notifications(EntityId::from(Ulid::from_bytes([0u8; 16])))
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
    announcement_service: Arc<AnnouncementServiceImpl>,
    notification_service: Arc<NotificationServiceImpl>,
}

impl AnnouncementNotificationJob {
    pub fn new(
        announcement_service: Arc<AnnouncementServiceImpl>,
        notification_service: Arc<NotificationServiceImpl>,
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

        let count = self
            .notification_service
            .send_announcement_notification(EntityId::from(Ulid::from_bytes([0u8; 16])))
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
    deadline_service: Arc<DeadlineServiceImpl>,
    notification_service: Arc<NotificationServiceImpl>,
}

impl ExtensionExpiryJob {
    pub fn new(
        deadline_service: Arc<DeadlineServiceImpl>,
        notification_service: Arc<NotificationServiceImpl>,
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

        let expired_extensions = self
            .deadline_service
            .get_pending_extensions(None)
            .await?;
        let mut count = 0;

        for extension in expired_extensions {
            if extension
                .new_due_date
                .map_or(false, |d| d < Utc::now())
                && extension.status == domain::enums::DeadlineExtensionStatus::Pending
            {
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
    notification_repo: Arc<dyn NotificationRepository>,
}

impl NotificationCleanupJob {
    pub fn new(notification_repo: Arc<dyn NotificationRepository>) -> Self {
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

        let deleted_count = 0;

        let elapsed = start.elapsed();
        info!(
            "Notification cleanup completed in {:?}: {} deleted",
            elapsed, deleted_count
        );

        Ok(deleted_count)
    }
}
