//! S3-Compatible File Storage Implementation

use application::ports::*;
use async_trait::async_trait;
use aws_config::BehaviorVersion as ConfigBehaviorVersion;
use aws_sdk_s3::{
    config::{BehaviorVersion, Credentials, Region},
    primitives::ByteStream,
    Client,
};
use domain::errors::{DomainError, DomainResult};
use std::sync::Arc;
use tracing::{error, info};
use uuid::Uuid;

/// S3-Compatible Storage Implementation
pub struct S3Storage {
    client: Client,
    bucket: String,
    base_url: String,
}

impl S3Storage {
    pub async fn new(
        config: &crate::config::S3Config,
    ) -> Result<Self, crate::errors::InfrastructureError> {
        let credentials = Credentials::new(
            &config.access_key,
            &config.secret_key,
            None,
            None,
            "s3-storage",
        );

        let region = Region::new(config.region.clone());

        let sdk_config = aws_config::defaults(ConfigBehaviorVersion::latest())
            .region(region)
            .credentials_provider(credentials)
            .endpoint_url(&config.endpoint)
            .load()
            .await;

        let client = Client::new(&sdk_config);

        // Test connection by checking bucket
        client
            .head_bucket()
            .bucket(&config.bucket)
            .send()
            .await
            .map_err(|e| crate::errors::InfrastructureError::Storage(e.to_string()))?;

        let base_url = if config.use_path_style {
            format!("{}/{}/", config.endpoint, config.bucket)
        } else {
            format!(
                "https://{}.{}/",
                config.bucket,
                config.endpoint.trim_start_matches("https://")
            )
        };

        Ok(Self {
            client,
            bucket: config.bucket.clone(),
            base_url,
        })
    }

    /// Upload a file
    pub async fn upload(
        &self,
        path: &str,
        content: &[u8],
        content_type: &str,
    ) -> DomainResult<String> {
        let key = if path.starts_with('/') {
            &path[1..]
        } else {
            path
        };

        let byte_stream = ByteStream::from(content.to_vec());

        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(byte_stream)
            .content_type(content_type)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        let url = format!("{}{}", self.base_url, key);
        info!("File uploaded: {}", url);
        Ok(url)
    }

    /// Download a file
    pub async fn download(&self, path: &str) -> DomainResult<Vec<u8>> {
        let key = if path.starts_with('/') {
            &path[1..]
        } else {
            path
        };

        let response = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        let data = response
            .body
            .collect()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        Ok(data.into_bytes().to_vec())
    }

    /// Delete a file
    pub async fn delete(&self, path: &str) -> DomainResult<()> {
        let key = if path.starts_with('/') {
            &path[1..]
        } else {
            path
        };

        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        info!("File deleted: {}", key);
        Ok(())
    }

    /// Get a presigned download URL
    pub async fn get_download_url(&self, path: &str, expires_in: u64) -> DomainResult<String> {
        let key = if path.starts_with('/') {
            &path[1..]
        } else {
            path
        };

        let presigned = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .presigned(
                aws_sdk_s3::presigning::PresigningConfig::expires_in(
                    std::time::Duration::from_secs(expires_in),
                )
                .map_err(|e| DomainError::ExternalService(e.to_string()))?,
            )
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        Ok(presigned.uri().to_string())
    }

    /// Get a presigned upload URL
    pub async fn get_upload_url(
        &self,
        path: &str,
        content_type: &str,
        expires_in: u64,
    ) -> DomainResult<UploadUrlResponse> {
        let key = if path.starts_with('/') {
            &path[1..]
        } else {
            path
        };

        let presigned = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_type(content_type)
            .presigned(
                aws_sdk_s3::presigning::PresigningConfig::expires_in(
                    std::time::Duration::from_secs(expires_in),
                )
                .map_err(|e| DomainError::ExternalService(e.to_string()))?,
            )
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        let mut required_headers = std::collections::HashMap::new();
        for (key, value) in presigned.headers() {
            required_headers.insert(
                key.to_string(),
                value.to_string(),
            );
        }

        Ok(UploadUrlResponse {
            upload_url: presigned.uri().to_string(),
            file_id: Uuid::new_v4(), // Caller should provide actual file ID
            expires_at: chrono::Utc::now() + chrono::Duration::seconds(expires_in as i64),
            required_headers,
        })
    }

    /// Check if file exists
    pub async fn exists(&self, path: &str) -> DomainResult<bool> {
        let key = if path.starts_with('/') {
            &path[1..]
        } else {
            path
        };

        match self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
        {
            Ok(_) => Ok(true),
            Err(e) => {
                if e.to_string().contains("404") || e.to_string().contains("NotFound") {
                    Ok(false)
                } else {
                    Err(DomainError::ExternalService(e.to_string()))
                }
            }
        }
    }

    /// Copy a file
    pub async fn copy(&self, from: &str, to: &str) -> DomainResult<()> {
        let from_key = if from.starts_with('/') {
            &from[1..]
        } else {
            from
        };
        let to_key = if to.starts_with('/') { &to[1..] } else { to };

        self.client
            .copy_object()
            .bucket(&self.bucket)
            .copy_source(format!("{}/{}", self.bucket, from_key))
            .key(to_key)
            .send()
            .await
            .map_err(|e| DomainError::ExternalService(e.to_string()))?;

        info!("File copied from {} to {}", from_key, to_key);
        Ok(())
    }

    /// Move a file (copy + delete)
    pub async fn move_file(&self, from: &str, to: &str) -> DomainResult<()> {
        self.copy(from, to).await?;
        self.delete(from).await
    }

    /// List files with prefix
    pub async fn list(&self, prefix: &str) -> DomainResult<Vec<String>> {
        let mut keys = Vec::new();
        let mut token = None;

        loop {
            let mut request = self
                .client
                .list_objects_v2()
                .bucket(&self.bucket)
                .prefix(prefix);

            if let Some(token) = token {
                request = request.continuation_token(token);
            }

            let response = request
                .send()
                .await
                .map_err(|e| DomainError::ExternalService(e.to_string()))?;

            for obj in response.contents() {
                if let Some(key) = obj.key() {
                    keys.push(key.to_string());
                }
            }

            if response.is_truncated().unwrap_or(false) {
                token = response.next_continuation_token().map(|s| s.to_string());
            } else {
                break;
            }
        }

        Ok(keys)
    }
}

#[async_trait]
impl FileStorage for S3Storage {
    async fn upload(&self, path: &str, content: &[u8], content_type: &str) -> DomainResult<String> {
        self.upload(path, content, content_type).await
    }

    async fn download(&self, path: &str) -> DomainResult<Vec<u8>> {
        self.download(path).await
    }

    async fn delete(&self, path: &str) -> DomainResult<()> {
        self.delete(path).await
    }

    async fn get_download_url(&self, path: &str, expires_in: u64) -> DomainResult<String> {
        self.get_download_url(path, expires_in).await
    }

    async fn get_upload_url(
        &self,
        path: &str,
        content_type: &str,
        expires_in: u64,
    ) -> DomainResult<String> {
        let response = self.get_upload_url(path, content_type, expires_in).await?;
        Ok(response.upload_url)
    }

    async fn exists(&self, path: &str) -> DomainResult<bool> {
        self.exists(path).await
    }

    async fn copy(&self, from: &str, to: &str) -> DomainResult<()> {
        self.copy(from, to).await
    }

    async fn move_file(&self, from: &str, to: &str) -> DomainResult<()> {
        self.move_file(from, to).await
    }

    async fn list(&self, prefix: &str) -> DomainResult<Vec<String>> {
        self.list(prefix).await
    }
}

/// Upload URL response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadUrlResponse {
    pub upload_url: String,
    pub file_id: Uuid,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub required_headers: std::collections::HashMap<String, String>,
}


