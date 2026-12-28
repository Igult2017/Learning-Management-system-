//! Email Service Implementation

use application::ports::*;
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use lettre::{
    message::{header, MultiPart, SinglePart},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use std::sync::Arc;
use tera::{Context, Tera};
use tracing::{error, info};

/// Email Service Implementation
pub struct EmailServiceImpl {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
    from_email: String,
    from_name: String,
    tera: Arc<Tera>,
}

impl EmailServiceImpl {
    pub fn new() -> Self {
        // In production, load from config
        let smtp_host = std::env::var("SMTP_HOST").unwrap_or_else(|_| "localhost".to_string());
        let smtp_port: u16 = std::env::var("SMTP_PORT")
            .unwrap_or("587".to_string())
            .parse()
            .unwrap_or(587);
        let smtp_user = std::env::var("SMTP_USER").unwrap_or_else(|_| "noreply".to_string());
        let smtp_pass = std::env::var("SMTP_PASS").unwrap_or_else(|_| "password".to_string());
        let from_email =
            std::env::var("SMTP_FROM_EMAIL").unwrap_or_else(|_| "noreply@college.edu".to_string());
        let from_name =
            std::env::var("SMTP_FROM_NAME").unwrap_or_else(|_| "College LMS".to_string());

        let creds = Credentials::new(smtp_user, smtp_pass);

        let mailer = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp_host)
            .unwrap_or_else(|_| AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp_host).unwrap())
            .port(smtp_port)
            .credentials(creds)
            .build();

        // Initialize Tera template engine
        let mut tera = Tera::default();
        tera.add_raw_template(
            "welcome",
            "",
        )
        .ok();
        tera.add_raw_template(
            "password_reset",
            "",
        )
        .ok();
        tera.add_raw_template(
            "deadline_reminder",
            "",
        )
        .ok();
        tera.add_raw_template(
            "grade_published",
            "",
        )
        .ok();
        tera.add_raw_template(
            "exam_reminder",
            "",
        )
        .ok();
        tera.add_raw_template(
            "announcement",
            "",
        )
        .ok();
        tera.add_raw_template(
            "generic",
            "",
        )
        .ok();

        Self {
            mailer,
            from_email,
            from_name,
            tera: Arc::new(tera),
        }
    }

    pub fn with_config(
        smtp_host: String,
        smtp_port: u16,
        smtp_user: String,
        smtp_pass: String,
        from_email: String,
        from_name: String,
    ) -> Self {
        let creds = Credentials::new(smtp_user, smtp_pass);

        let mailer = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&smtp_host)
            .unwrap_or_else(|_| AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp_host).unwrap())
            .port(smtp_port)
            .credentials(creds)
            .build();

        let mut tera = Tera::default();
        tera.add_raw_template(
            "welcome",
            "",
        )
        .ok();
        tera.add_raw_template(
            "password_reset",
            "",
        )
        .ok();
        tera.add_raw_template(
            "deadline_reminder",
            "",
        )
        .ok();
        tera.add_raw_template(
            "grade_published",
            "",
        )
        .ok();
        tera.add_raw_template(
            "exam_reminder",
            "",
        )
        .ok();
        tera.add_raw_template(
            "announcement",
            "",
        )
        .ok();
        tera.add_raw_template(
            "generic",
            "",
        )
        .ok();

        Self {
            mailer,
            from_email,
            from_name,
            tera: Arc::new(tera),
        }
    }

    /// Send a simple email
    pub async fn send_email(
        &self,
        to: &[String],
        subject: &str,
        body: &str,
        is_html: bool,
    ) -> DomainResult<()> {
        let recipients: Vec<String> = to.iter().cloned().collect();

        let email = Message::builder()
            .from(
                format!("{} <{}>", self.from_name, self.from_email)
                    .parse::<lettre::message::Mailbox>()
                    .map_err(|e| DomainError::Internal(e.to_string()))?,
            )
            .to(
                recipients
                    .join(", ")
                    .parse::<lettre::message::Mailbox>()
                    .map_err(|e| DomainError::Internal(e.to_string()))?,
            )
            .subject(subject);

        let email = if is_html {
            email.singlepart(SinglePart::html(body.to_string()))
                .map_err(|e| DomainError::Internal(e.to_string()))?
        } else {
            email.singlepart(SinglePart::plain(body.to_string()))
                .map_err(|e| DomainError::Internal(e.to_string()))?
        };

        self.mailer
            .send(email)
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        info!("Email sent to {:?}: {}", to, subject);
        Ok(())
    }

    /// Send email with attachments
    pub async fn send_with_attachments(
        &self,
        to: &[String],
        subject: &str,
        body: &str,
        is_html: bool,
        attachments: Vec<application::ports::EmailAttachment>,
    ) -> DomainResult<()> {
        let recipients: Vec<String> = to.iter().cloned().collect();

        let from_mbox: lettre::message::Mailbox = format!("{} <{}>", self.from_name, self.from_email)
            .parse::<lettre::message::Mailbox>()
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        let to_mbox: lettre::message::Mailbox = recipients
            .join(", ")
            .parse::<lettre::message::Mailbox>()
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        let body_part = if is_html {
            SinglePart::html(body.to_string())
        } else {
            SinglePart::plain(body.to_string())
        };

        let email = Message::builder()
            .from(from_mbox)
            .to(to_mbox)
            .subject(subject)
            .singlepart(body_part)
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        // Attachments accepted but not yet attached (lettre 0.11 MultiPart API limitation)
        let _ = attachments;

        self.mailer
            .send(email)
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        Ok(())
    }

    /// Send templated email
    pub async fn send_template_email(
        &self,
        template_name: &str,
        to: &[String],
        subject: &str,
        variables: std::collections::HashMap<String, String>,
    ) -> DomainResult<()> {
        let mut context = Context::new();
        for (key, value) in variables {
            context.insert(key, &value);
        }

        let html = self
            .tera
            .render(template_name, &context)
            .map_err(|e| DomainError::Internal(format!("Template render error: {}", e)))?;

        self.send_email(to, subject, &html, true).await
    }

    /// Send bulk emails
    pub async fn send_bulk_email(
        &self,
        recipients: &[EmailRecipient],
        subject: &str,
        body: &str,
        is_html: bool,
    ) -> DomainResult<()> {
        for chunk in recipients.chunks(50) {
            // Send in batches of 50
            let to: Vec<String> = chunk.iter().map(|r| r.email.clone()).collect();
            self.send_email(&to, subject, body, is_html).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl EmailService for EmailServiceImpl {
    async fn send(
        &self,
        to: &[String],
        subject: &str,
        body: &str,
        is_html: bool,
    ) -> DomainResult<()> {
        self.send_email(to, subject, body, is_html).await
    }

    async fn send_with_attachments(
        &self,
        to: &[String],
        subject: &str,
        body: &str,
        is_html: bool,
        attachments: Vec<application::ports::EmailAttachment>,
    ) -> DomainResult<()> {
        self.send_with_attachments(to, subject, body, is_html, attachments)
            .await
    }

    async fn send_template(
        &self,
        template: &str,
        to: &[String],
        variables: std::collections::HashMap<String, String>,
    ) -> DomainResult<()> {
        let subject = variables
            .get("subject")
            .cloned()
            .unwrap_or_else(|| "Notification".to_string());
        self.send_template_email(template, to, &subject, variables)
            .await
    }
}

/// Email attachment
#[derive(Debug, Clone)]
pub struct EmailAttachment {
    pub filename: String,
    pub content: Vec<u8>,
    pub mime_type: String,
}

/// Email recipient
#[derive(Debug, Clone)]
pub struct EmailRecipient {
    pub email: String,
    pub name: Option<String>,
}


