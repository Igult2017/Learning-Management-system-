//! File Storage Services

use crate::ports::*;
use domain::{
    entities::*,
    enums::*,
    value_objects::*,
    errors::{DomainError, DomainResult},
    EntityId,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};

/// File Service
#[async_trait]
pub trait FileService: Send + Sync {
    async fn upload_file(&self, cmd: UploadFileCommand) -> DomainResult<StoredFile>;
    async fn upload_multiple_files(&self, cmd: UploadMultipleFilesCommand) -> DomainResult<Vec<StoredFile>>;
    async fn get_file(&self, id: EntityId) -> DomainResult<StoredFile>;
    async fn get_file_metadata(&self, id: EntityId) -> DomainResult<FileMetadata>;
    async fn delete_file(&self, id: EntityId) -> DomainResult<()>;
    async fn get_file_download_url(&self, id: EntityId, expires_in: Option<u64>) -> DomainResult<String>;
    async fn get_file_upload_url(&self, cmd: GetUploadUrlCommand) -> DomainResult<UploadUrlResponse>;
    async fn list_files(&self, params: FileListParams) -> DomainResult<PaginatedResult<StoredFile>>;
    async fn get_file_usage_stats(&self) -> DomainResult<FileUsageStats>;
    async fn verify_file_integrity(&self, id: EntityId) -> DomainResult<bool>;
    async fn move_file(&self, id: EntityId, new_path: String) -> DomainResult<StoredFile>;
    async fn copy_file(&self, id: EntityId, new_path: String) -> DomainResult<StoredFile>;

/// Commands
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadFileCommand {
    pub file_name: String,
    pub content_type: String,
    pub file_size: u64,
    pub content: Vec<u8>,
    pub file_type: FileType,
    pub uploaded_by: EntityId,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_public: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadMultipleFilesCommand {
    pub files: Vec<UploadFileCommand>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GetUploadUrlCommand {
    pub file_name: String,
    pub content_type: String,
    pub file_size: u64,
    pub file_type: FileType,
    pub uploaded_by: EntityId,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub expires_in: Option<u64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileListParams {
    pub pagination: Pagination,
    pub filters: FileFilters,
    pub sort: Option<Sort>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct FileFilters {
    pub file_type: Option<FileType>,
    pub uploaded_by: Option<EntityId>,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_public: Option<bool>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

/// Response types
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StoredFile {
    pub id: EntityId,
    pub file_name: String,
    pub original_name: String,
    pub content_type: String,
    pub file_size: u64,
    pub file_type: FileType,
    pub storage_path: String,
    pub checksum: String,
    pub uploaded_by: EntityId,
    pub reference_id: Option<EntityId>,
    pub reference_type: Option<String>,
    pub is_public: bool,
    pub download_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UploadUrlResponse {
    pub upload_url: String,
    pub file_id: EntityId,
    pub expires_at: DateTime<Utc>,
    pub required_headers: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FileUsageStats {
    pub total_files: u64,
    pub total_size_bytes: u64,
    pub files_by_type: std::collections::HashMap<FileType, u64>,
    pub size_by_type: std::collections::HashMap<FileType, u64>,
    pub oldest_file: Option<DateTime<Utc>>,
    pub newest_file: Option<DateTime<Utc>>,
}

/// File validation
pub fn validate_file_upload(
    file_name: &str,
    content_type: &str,
    file_size: u64,
    file_type: FileType,
) -> DomainResult<()> {
    // Check file size limits
    let max_size = match file_type {
        FileType::ProfileImage => 5 * 1024 * 1024,      // 5 MB
        FileType::CourseMaterial => 100 * 1024 * 1024,  // 100 MB
        FileType::LessonContent => 50 * 1024 * 1024,    // 50 MB
        FileType::VideoResource => 500 * 1024 * 1024,   // 500 MB
        FileType::AssignmentSubmission => 50 * 1024 * 1024, // 50 MB
        FileType::ExaminationAttachment => 20 * 1024 * 1024, // 20 MB
        FileType::Receipt => 10 * 1024 * 1024,          // 10 MB
        FileType::AcademicDocument => 20 * 1024 * 1024, // 20 MB
        FileType::Other => 10 * 1024 * 1024,            // 10 MB
    };

    if file_size > max_size {
        return Err(DomainError::FileSizeExceeded(max_size));
    }

    // Validate file extension matches content type
    let allowed_extensions = get_allowed_extensions(file_type);
    let extension = std::path::Path::new(file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_lowercase();

    if !allowed_extensions.contains(&extension.as_str()) {
        return Err(DomainError::InvalidFileType(format!(
            "Extension .{} not allowed for file type {:?}",
            extension, file_type
        )));
    }

    // Validate content type
    let allowed_mime_types = get_allowed_mime_types(file_type);
    if !allowed_mime_types.contains(&content_type) {
        return Err(DomainError::InvalidFileType(format!(
            "MIME type {} not allowed for file type {:?}",
            content_type, file_type
        )));
    }

    Ok(())
}

fn get_allowed_extensions(file_type: FileType) -> Vec<&'static str> {
    match file_type {
        FileType::ProfileImage => vec!["jpg", "jpeg", "png", "webp"],
        FileType::CourseMaterial => vec!["pdf", "doc", "docx", "ppt", "pptx", "xls", "xlsx", "txt", "zip"],
        FileType::LessonContent => vec!["pdf", "doc", "docx", "ppt", "pptx", "html", "txt"],
        FileType::VideoResource => vec!["mp4", "webm", "mov", "avi", "mkv"],
        FileType::AssignmentSubmission => vec!["pdf", "doc", "docx", "txt", "zip", "jpg", "jpeg", "png"],
        FileType::ExaminationAttachment => vec!["pdf", "doc", "docx", "txt", "jpg", "jpeg", "png"],
        FileType::Receipt => vec!["pdf", "jpg", "jpeg", "png"],
        FileType::AcademicDocument => vec!["pdf", "doc", "docx", "txt"],
        FileType::Other => vec!["pdf", "doc", "docx", "txt", "jpg", "jpeg", "png", "zip"],
    }
}

fn get_allowed_mime_types(file_type: FileType) -> Vec<&'static str> {
    match file_type {
        FileType::ProfileImage => vec!["image/jpeg", "image/png", "image/webp"],
        FileType::CourseMaterial => vec![
            "application/pdf",
            "application/msword",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "application/vnd.ms-powerpoint",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            "application/vnd.ms-excel",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "text/plain",
            "application/zip",
        ],
        FileType::LessonContent => vec![
            "application/pdf",
            "application/msword",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "application/vnd.ms-powerpoint",
            "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            "text/html",
            "text/plain",
        ],
        FileType::VideoResource => vec![
            "video/mp4",
            "video/webm",
            "video/quicktime",
            "video/x-msvideo",
            "video/x-matroska",
        ],
        FileType::AssignmentSubmission => vec![
            "application/pdf",
            "application/msword",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "text/plain",
            "application/zip",
            "image/jpeg",
            "image/png",
        ],
        FileType::ExaminationAttachment => vec![
            "application/pdf",
            "application/msword",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "text/plain",
            "image/jpeg",
            "image/png",
        ],
        FileType::Receipt => vec!["application/pdf", "image/jpeg", "image/png"],
        FileType::AcademicDocument => vec![
            "application/pdf",
            "application/msword",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "text/plain",
        ],
        FileType::Other => vec![
            "application/pdf",
            "application/msword",
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "text/plain",
            "image/jpeg",
            "image/png",
            "application/zip",
        ],
    }
}