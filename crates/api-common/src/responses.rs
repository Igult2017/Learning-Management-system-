//! Common API Responses

use api_common::pagination::{PaginatedResult, Pagination};
use serde::{Deserialize, Serialize};

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: T,
    pub meta: Option<ResponseMeta>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data,
            meta: None,
        }
    }

    pub fn with_meta(data: T, meta: ResponseMeta) -> Self {
        Self {
            success: true,
            data,
            meta: Some(meta),
        }
    }
}

/// Response metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseMeta {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub total: Option<u64>,
    pub total_pages: Option<u32>,
    pub timestamp: String,
}

impl ResponseMeta {
    pub fn from_pagination(pagination: &Pagination, total: u64) -> Self {
        let total_pages = ((total as f64) / (pagination.per_page as f64)).ceil() as u32;
        Self {
            page: Some(pagination.page),
            per_page: Some(pagination.per_page),
            total: Some(total),
            total_pages: Some(total_pages),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }
    }
}

/// Paginated API response
pub type PaginatedApiResponse<T> = ApiResponse<PaginatedResult<T>>;

impl<T> PaginatedApiResponse<T> {
    pub fn new(items: Vec<T>, total: u64, pagination: Pagination) -> Self {
        let result = PaginatedResult::new(items, total, pagination);
        let meta = ResponseMeta::from_pagination(&pagination, total);
        ApiResponse::with_meta(result, meta)
    }
}

/// Created response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedResponse<T> {
    pub success: bool,
    pub data: T,
    pub location: String,
}

impl<T> CreatedResponse<T> {
    pub fn new(data: T, location: String) -> Self {
        Self {
            success: true,
            data,
            location,
        }
    }
}

/// No content response
pub type NoContentResponse = ApiResponse<()>;

/// Error response (handled by ApiError)
/// See errors.rs for error response structure