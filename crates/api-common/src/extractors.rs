//! Common API Extractors

use api_common::errors::{ApiError, ApiResult};
use axum::{
    extract::{FromRequestParts, Query, State},
    http::{request::Parts, StatusCode},
    Json,
};
use axum_extra::extract::{CookieJar, SignedCookieJar};
use serde::de::DeserializeOwned;
use std::sync::Arc;
use validator::Validate;

/// Validated JSON extractor
pub struct ValidatedJson<T>(pub T);

impl<T> FromRequestParts<()> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate + Send,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &()) -> Result<Self, Self::Rejection> {
        let body = axum::body::Bytes::from_request_parts(parts, &())
            .await
            .map_err(|_| ApiError::BadRequest("Invalid request body".into()))?;

        let value: T = serde_json::from_slice(&body)
            .map_err(|e| ApiError::BadRequest(format!("Invalid JSON: {}", e)))?;

        value.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedJson(value))
    }
}

/// Validated Query extractor
pub struct ValidatedQuery<T>(pub T);

impl<T> FromRequestParts<()> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Send,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &()) -> Result<Self, Self::Rejection> {
        let query = Query::<T>::from_request_parts(parts, &())
            .await
            .map_err(|_| ApiError::BadRequest("Invalid query parameters".into()))?;

        query.0.validate()
            .map_err(|e| ApiError::Validation(e.to_string()))?;

        Ok(ValidatedQuery(query.0))
    }
}

/// Validated Path extractor
pub struct ValidatedPath<T>(pub T);

impl<T> FromRequestParts<()> for ValidatedPath<T>
where
    T: DeserializeOwned + Validate + Send,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &()) -> Result<Self, Self::Rejection> {
        let path = axum::extract::Path::<T>::from_request_parts(parts, &())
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
        let jar = CookieJar::from_headers(&parts.headers);
        let signed_jar = jar.signed(std::env::var("COOKIE_SECRET").unwrap_or_else(|_| "secret".into()));
        Ok(SignedCookieJarExtractor(signed_jar))
    }
}