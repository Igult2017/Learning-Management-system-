//! Common API Extractors

use api_common::errors::{ApiError, ApiResult};
use axum::{
    body::Bytes,
    extract::{FromRequest, FromRequestParts, Path, Query, State},
    http::{Request, request::Parts, StatusCode},
    Request,
    Json,
};
use axum_extra::extract::{CookieJar, SignedCookieJar};
use cookie::Cookie;
use cookie::Key;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use validator::Validate;
use uuid::Uuid;

/// Validated JSON extractor - uses FromRequest for body-consuming extractors
pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let body = req.into_body();
        let bytes = axum::body::to_bytes(body, usize::MAX)
            .await
            .map_err(|_| ApiError::BadRequest("Invalid request body".into()))?;

        let value: T = serde_json::from_slice(&bytes)
            .map_err(|e| ApiError::BadRequest(format!("Invalid JSON: {}", e)))?;

        value.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedJson(value))
    }
}

/// Query extractor for validated types
/// For primitive types (u32, u64, Option<u64>, etc.), use regular Query instead
pub struct ValidatedQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let query = Query::<T>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::BadRequest("Invalid query parameters".into()))?;

        query.0.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedQuery(query.0))
    }
}

/// Validated Path extractor for types implementing Validate
/// For UUID and primitive types, use regular Path<Uuid> or Path<u32> instead
pub struct ValidatedPath<T>(pub T);

impl<T, S> FromRequestParts<S> for ValidatedPath<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let path = Path::<T>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::BadRequest("Invalid path parameters".into()))?;

        path.0.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedPath(path.0))
    }
}

/// Wrapper for UUID that implements Validate for path extraction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ValidatedUuid(pub Uuid);

impl Validate for ValidatedUuid {
    fn validate(&self) -> Result<(), validator::ValidationErrors> {
        Ok(())
    }
}

impl From<Uuid> for ValidatedUuid {
    fn from(uuid: Uuid) -> Self {
        ValidatedUuid(uuid)
    }
}

impl From<ValidatedUuid> for Uuid {
    fn from(val: ValidatedUuid) -> Self {
        val.0
    }
}

/// Wrapper for u32 that implements Validate for path extraction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ValidatedU32(pub u32);

impl Validate for ValidatedU32 {
    fn validate(&self) -> Result<(), validator::ValidationErrors> {
        Ok(())
    }
}

impl From<u32> for ValidatedU32 {
    fn from(val: u32) -> Self {
        ValidatedU32(val)
    }
}

impl From<ValidatedU32> for u32 {
    fn from(val: ValidatedU32) -> Self {
        val.0
    }
}

/// Wrapper for Option<u64> that implements Validate for query extraction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ValidatedOptionU64(pub Option<u64>);

impl Validate for ValidatedOptionU64 {
    fn validate(&self) -> Result<(), validator::ValidationErrors> {
        Ok(())
    }
}

impl From<Option<u64>> for ValidatedOptionU64 {
    fn from(val: Option<u64>) -> Self {
        ValidatedOptionU64(val)
    }
}

impl From<ValidatedOptionU64> for Option<u64> {
    fn from(val: ValidatedOptionU64) -> Self {
        val.0
    }
}

/// Validated JSON extractor - uses FromRequest for body-consuming extractors
pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let body = req.into_body();
        let bytes = axum::body::to_bytes(body, usize::MAX)
            .await
            .map_err(|_| ApiError::BadRequest("Invalid request body".into()))?;

        let value: T = serde_json::from_slice(&bytes)
            .map_err(|e| ApiError::BadRequest(format!("Invalid JSON: {}", e)))?;

        value.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedJson(value))
    }
}

/// Query extractor for validated types
/// For primitive types (u32, u64, Option<u64>, etc.), use regular Query instead
pub struct ValidatedQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let query = Query::<T>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::BadRequest("Invalid query parameters".into()))?;

        query.0.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedQuery(query.0))
    }
}

/// Validated Path extractor for types implementing Validate
/// For UUID and primitive types, use regular Path<Uuid> or Path<u32> instead
pub struct ValidatedPath<T>(pub T);

impl<T, S> FromRequestParts<S> for ValidatedPath<T>
where
    T: DeserializeOwned + Validate + Send,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let path = Path::<T>::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::BadRequest("Invalid path parameters".into()))?;

        path.0.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedPath(path.0))
    }
}

/// Authenticated user extractor
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: domain::value_objects::EntityId,
    pub email: String,
    pub role: domain::enums::UserRole,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or(ApiError::Unauthorized("Authentication required".into()))
    }
}

/// Optional authenticated user extractor
pub struct OptionalAuthUser(pub Option<AuthUser>);

impl<S> FromRequestParts<S> for OptionalAuthUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(OptionalAuthUser(parts.extensions.get::<AuthUser>().cloned()))
    }
}

/// Signed cookie jar extractor
pub struct SignedCookieJarExtractor(pub SignedCookieJar);

impl<S> FromRequestParts<S> for SignedCookieJarExtractor
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract cookie secret from environment (no hardcoded fallback)
        let secret = std::env::var("COOKIE_SECRET")
            .map_err(|_| ApiError::Internal("COOKIE_SECRET not configured".into()))?;
        let key = Key::derive_from(secret.as_bytes());
        
        // Create signed cookie jar from headers with the key
        let jar = CookieJar::from_headers(&parts.headers);
        let key = Key::derive_from(secret.as_bytes());
        let mut signed_jar = SignedCookieJar::new(key);
        
        // Add cookies from the original jar to the signed jar
        for cookie in jar.iter() {
            signed_jar.add(cookie.clone());
        }
        
        Ok(SignedCookieJarExtractor(signed_jar))
    }
}