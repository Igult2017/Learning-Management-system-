//! SMS and WhatsApp Service Implementation

use application::ports::*;
use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{error, info};

/// SMS Service Implementation
pub struct SmsServiceImpl {
    client: Client,
    provider: String,
    api_key: String,
    api_secret: String,
    from_number: String,
    whatsapp_from_number: Option<String>,
}

impl SmsServiceImpl {
    pub fn new() -> Self {
        let provider = std::env::var("SMS_PROVIDER").unwrap_or_else(|_| "twilio".to_string());
        let api_key = std::env::var("SMS_API_KEY").unwrap_or_default();
        let api_secret = std::env::var("SMS_API_SECRET").unwrap_or_default();
        let from_number = std::env::var("SMS_FROM_NUMBER").unwrap_or_default();
        let whatsapp_from_number = std::env::var("WHATSAPP_FROM_NUMBER").ok();

        Self {
            client: Client::new(),
            provider,
            api_key,
            api_secret,
            from_number,
            whatsapp_from_number,
        }
    }

    pub fn with_config(
        provider: String,
        api_key: String,
        api_secret: String,
        from_number: String,
        whatsapp_from_number: Option<String>,
    ) -> Self {
        Self {
            client: Client::new(),
            provider,
            api_key,
            api_secret,
            from_number,
            whatsapp_from_number,
        }
    }

    /// Send a single SMS
    pub async fn send_sms(&self, to: &str, message: &str) -> DomainResult<()> {
        match self.provider.as_str() {
            "twilio" => self.send_twilio(to, message).await,
            "plivo" => self.send_plivo(to, message).await,
            "vonage" => self.send_vonage(to, message).await,
            _ => Err(DomainError::ExternalService(format!(
                "Unsupported SMS provider: {}",
                self.provider
            ))),
        }
    }

    /// Send a single WhatsApp message
    pub async fn send_whatsapp(&self, to: &str, message: &str) -> DomainResult<()> {
        match self.provider.as_str() {
            "twilio" => self.send_twilio_whatsapp(to, message).await,
            _ => Err(DomainError::ExternalService(format!(
                "WhatsApp not supported for provider: {}",
                self.provider
            ))),
        }
    }

    /// Send bulk SMS
    pub async fn send_bulk_sms(
        &self,
        recipients: &[SmsRecipient],
        message: &str,
    ) -> DomainResult<()> {
        for chunk in recipients.chunks(50) {
            for recipient in chunk {
                self.send_sms(&recipient.phone, message).await?;
            }
        }
        Ok(())
    }

    /// Send bulk WhatsApp
    pub async fn send_bulk_whatsapp(
        &self,
        recipients: &[SmsRecipient],
        message: &str,
    ) -> DomainResult<()> {
        for chunk in recipients.chunks(50) {
            for recipient in chunk {
                self.send_whatsapp(&recipient.phone, message).await?;
            }
        }
        Ok(())
    }

    /// Send via Twilio (SMS)
    async fn send_twilio(&self, to: &str, message: &str) -> DomainResult<()> {
        let url = format!(
            "https://api.twilio.com/2010-04-01/Accounts/{}/Messages.json",
            self.api_key
        );

        let params = [("To", to), ("From", &self.from_number), ("Body", message)];

        let response = self
            .client
            .post(&url)
            .basic_auth(&self.api_key, Some(&self.api_secret))
            .form(&params)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            error!("Twilio SMS failed: {}", error_text);
            return Err(DomainError::ExternalService(format!(
                "Twilio error: {}",
                error_text
            )));
        }

        info!("SMS sent via Twilio to {}", to);
        Ok(())
    }

    /// Send via Twilio WhatsApp Business API
    async fn send_twilio_whatsapp(&self, to: &str, message: &str) -> DomainResult<()> {
        let from = self.whatsapp_from_number.as_deref().unwrap_or(&self.from_number);
        let url = format!(
            "https://api.twilio.com/2010-04-01/Accounts/{}/Messages.json",
            self.api_key
        );

        let params = [
            ("To", &format!("whatsapp:{}", to)),
            ("From", &format!("whatsapp:{}", from)),
            ("Body", message),
        ];

        let response = self
            .client
            .post(&url)
            .basic_auth(&self.api_key, Some(&self.api_secret))
            .form(&params)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            error!("Twilio WhatsApp failed: {}", error_text);
            return Err(DomainError::ExternalService(format!(
                "Twilio WhatsApp error: {}",
                error_text
            )));
        }

        info!("WhatsApp sent via Twilio to {}", to);
        Ok(())
    }

    /// Send via Plivo
    async fn send_plivo(&self, to: &str, message: &str) -> DomainResult<()> {
        let url = format!("https://api.plivo.com/v1/Account/{}/Message/", self.api_key);

        let params = [("src", self.from_number.as_str()), ("dst", to), ("text", message)];

        let response = self
            .client
            .post(&url)
            .basic_auth(&self.api_key, Some(&self.api_secret))
            .form(&params)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(DomainError::ExternalService(format!(
                "Plivo error: {}",
                error_text
            )));
        }

        info!("SMS sent via Plivo to {}", to);
        Ok(())
    }

    /// Send via Vonage (Nexmo)
    async fn send_vonage(&self, to: &str, message: &str) -> DomainResult<()> {
        let url = "https://rest.nexmo.com/sms/json";

        let params = [
            ("api_key", self.api_key.as_str()),
            ("api_secret", self.api_secret.as_str()),
            ("to", to),
            ("from", self.from_number.as_str()),
            ("text", message),
        ];

        let response = self
            .client
            .post(url)
            .form(&params)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(DomainError::ExternalService(format!(
                "Vonage error: {}",
                error_text
            )));
        }

        info!("SMS sent via Vonage to {}", to);
        Ok(())
    }
}

#[async_trait]
impl SmsService for SmsServiceImpl {
    async fn send(&self, to: &str, message: &str) -> DomainResult<()> {
        self.send_sms(to, message).await
    }

    async fn send_bulk(&self, recipients: &[(String, String)], message: &str) -> DomainResult<()> {
        for (to, _) in recipients {
            self.send_sms(to, message).await?;
        }
        Ok(())
    }
}

/// SMS/WhatsApp recipient
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsRecipient {
    pub phone: String,
    pub name: Option<String>,
}

/// WhatsApp message template for business API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatsAppTemplate {
    pub name: String,
    pub language: String,
    pub components: Vec<WhatsAppComponent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatsAppComponent {
    pub r#type: String,
    pub parameters: Option<Vec<WhatsAppParameter>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatsAppParameter {
    pub r#type: String,
    pub text: Option<String>,
}


