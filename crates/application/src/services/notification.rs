//! Notification Services

use crate::common::{
    EntityId, Notification, NotificationChannel, NotificationFilters, NotificationListParams,
    NotificationType, PaginatedResult, Pagination, Sort,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use domain::errors::{DomainError, DomainResult};

/// Notification Service
#[async_trait]
pub trait NotificationService: Send + Sync {
    async fn create_notification(
        &self,
        cmd: CreateNotificationCommand,
    ) -> DomainResult<Notification>;
    async fn bulk_create_notifications(
        &self,
        cmd: BulkCreateNotificationCommand,
    ) -> DomainResult<Vec<Notification>>;
    async fn get_notification(&self, id: EntityId) -> DomainResult<Notification>;
    async fn mark_as_read(&self, id: EntityId) -> DomainResult<Notification>;
    async fn mark_all_as_read(&self, user_id: EntityId) -> DomainResult<u32>;
    async fn delete_notification(&self, id: EntityId) -> DomainResult<()>;
    async fn list_notifications(
        &self,
        params: NotificationListParams,
    ) -> DomainResult<PaginatedResult<Notification>>;
    async fn get_unread_count(&self, user_id: EntityId) -> DomainResult<u32>;
    async fn send_deadline_reminders(&self) -> DomainResult<u32>;
    async fn send_examination_reminders(&self) -> DomainResult<u32>;
    async fn send_grade_notifications(&self, course_id: EntityId) -> DomainResult<u32>;
    async fn send_announcement_notification(&self, announcement_id: EntityId) -> DomainResult<u32>;
    async fn send_custom_notification(
        &self,
        cmd: SendCustomNotificationCommand,
    ) -> DomainResult<u32>;
}

/// Email Service
#[async_trait]
pub trait EmailService: Send + Sync {
    async fn send_email(&self, cmd: SendEmailCommand) -> DomainResult<()>;
    async fn send_bulk_email(&self, cmd: SendBulkEmailCommand) -> DomainResult<()>;
    async fn send_template_email(&self, cmd: SendTemplateEmailCommand) -> DomainResult<()>;
}

/// SMS Service
#[async_trait]
pub trait SmsService: Send + Sync {
    async fn send_sms(&self, cmd: SendSmsCommand) -> DomainResult<()>;
    async fn send_bulk_sms(&self, cmd: SendBulkSmsCommand) -> DomainResult<()>;
    async fn send_whatsapp(&self, cmd: SendSmsCommand) -> DomainResult<()>;
    async fn send_bulk_whatsapp(&self, cmd: SendBulkSmsCommand) -> DomainResult<()>;
}

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateNotificationCommand {
    pub user_id: EntityId,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BulkCreateNotificationCommand {
    pub user_ids: Vec<EntityId>,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendCustomNotificationCommand {
    pub user_ids: Vec<EntityId>,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub send_email: bool,
    pub send_sms: bool,
    pub send_whatsapp: bool,
    pub send_push: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendEmailCommand {
    pub to: Vec<String>,
    pub subject: String,
    pub body: String,
    pub is_html: bool,
    pub attachments: Vec<EmailAttachment>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendBulkEmailCommand {
    pub recipients: Vec<EmailRecipient>,
    pub subject: String,
    pub body: String,
    pub is_html: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmailRecipient {
    pub email: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendTemplateEmailCommand {
    pub template_name: String,
    pub recipients: Vec<EmailRecipient>,
    pub variables: std::collections::HashMap<String, String>,
    pub attachments: Vec<EmailAttachment>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmailAttachment {
    pub filename: String,
    pub content: Vec<u8>,
    pub mime_type: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendSmsCommand {
    pub to: String,
    pub message: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendBulkSmsCommand {
    pub recipients: Vec<SmsRecipient>,
    pub message: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SmsRecipient {
    pub phone: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendWhatsAppCommand {
    pub to: String,
    pub message: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SendBulkWhatsAppCommand {
    pub recipients: Vec<SmsRecipient>,
    pub message: String,
}

/// Notification preferences
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NotificationPreferences {
    pub user_id: EntityId,
    pub email_enabled: bool,
    pub sms_enabled: bool,
    pub push_enabled: bool,
    pub in_app_enabled: bool,
    pub deadline_reminders: bool,
    pub grade_notifications: bool,
    pub announcement_notifications: bool,
    pub assignment_notifications: bool,
    pub examination_notifications: bool,
    pub reminder_schedule: Vec<ReminderTiming>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReminderTiming {
    pub event_type: String,
    pub before_minutes: u32,
}
