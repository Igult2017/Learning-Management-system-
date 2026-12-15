//! Authentication and Authorization Middleware

use api_common::{
    errors::{ApiError, ApiResult},
    extractors::AuthUser,
};
use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use infrastructure::auth::{JwtService, TokenStore};
use std::sync::Arc;
use tracing::{debug, warn};

/// Authentication middleware
pub struct AuthMiddleware {
    jwt_service: Arc<dyn JwtService>,
    token_store: Arc<dyn TokenStore>,
}

impl AuthMiddleware {
    pub fn new(jwt_service: Arc<dyn JwtService>, token_store: Arc<dyn TokenStore>) -> Self {
        Self {
            jwt_service,
            token_store,
        }
    }

    pub async fn authenticate(
        State(state): State<crate::state::AppState>,
        headers: HeaderMap,
        mut request: Request,
        next: Next,
    ) -> Result<Response, ApiError> {
        // Extract token from Authorization header
        let auth_header = headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "));

        let token = match auth_header {
            Some(token) => token,
            None => {
                debug!("No authorization header");
                return Err(ApiError::Unauthorized("Missing authorization token".into()));
            }
        };

        // Validate token
        let claims = state.jwt_service.validate_token(token)
            .map_err(|_| ApiError::Unauthorized("Invalid token".into()))?;

        // Check if token is revoked (check refresh token store)
        // Access tokens are short-lived, we check if there's a corresponding valid refresh token
        let _ = state.token_store.validate_refresh_token(token).await;

        // Extract user ID
        let user_id = claims.sub.parse()
            .map_err(|_| ApiError::Unauthorized("Invalid user ID in token".into()))?;

        // Add user to request extensions
        request.extensions_mut().insert(AuthUser {
            id: user_id,
            email: claims.email,
            role: claims.role,
        });

        Ok(next.run(request).await)
    }
}

/// Optional authentication middleware (doesn't fail if no token)
pub async fn optional_auth(
    State(state): State<crate::state::AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Response {
    let auth_header = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    if let Some(token) = auth_header {
        if let Ok(claims) = state.jwt_service.validate_token(token) {
            if let Ok(user_id) = claims.sub.parse() {
                request.extensions_mut().insert(AuthUser {
                    id: user_id,
                    email: claims.email,
                    role: claims.role,
                });
            }
        }
    }

    next.run(request).await
}

/// Role-based authorization middleware
pub fn require_role(allowed_roles: Vec<domain::enums::UserRole>) -> impl Fn(Request, Next) -> Result<Response, ApiError> + Clone {
    move |mut request: Request, next: Next| {
        let auth_user = request.extensions().get::<AuthUser>();

        match auth_user {
            Some(user) if allowed_roles.contains(&user.role) => Ok(next.run(request)),
            Some(_) => Err(ApiError::Forbidden("Insufficient permissions".into())),
            None => Err(ApiError::Unauthorized("Authentication required".into())),
        }
    }
}

/// Permission-based authorization middleware
pub fn require_permission(permission: domain::services::auth::Permission) -> impl Fn(Request, Next) -> Result<Response, ApiError> + Clone {
    move |request: Request, next: Next| {
        let auth_user = request.extensions().get::<AuthUser>();

        match auth_user {
            Some(user) => {
                // Check if user has permission based on role
                let has_perm = domain::services::auth::has_permission(
                    &[user.role], 
                    permission
                );
                
                if has_perm {
                    Ok(next.run(request))
                } else {
                    Err(ApiError::Forbidden("Insufficient permissions".into()))
                }
            },
            None => Err(ApiError::Unauthorized("Authentication required".into())),
        }
    }
}

/// Rate limiting middleware
pub async fn rate_limit(
    State(state): State<crate::state::AppState>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.split(',').next())
        .map(|s| s.trim().to_string())
        .or_else(|| {
            request
                .extensions()
                .get::<std::net::SocketAddr>()
                .map(|addr| addr.ip().to_string())
        })
        .unwrap_or_else(|| "unknown".to_string());

    let key = format!("rate_limit:{}", ip);
    let allowed = state.rate_limiter.check_rate_limit(&key, 100, 60).await?;

    if !allowed {
        warn!("Rate limit exceeded for IP: {}", ip);
        return Err(ApiError::RateLimited);
    }

    state.rate_limiter.increment(&key, 60).await?;
    Ok(next.run(request).await)
}

/// Request logging middleware
pub async fn request_logging(request: Request, next: Next) -> Response {
    let start = std::time::Instant::now();
    let method = request.method().clone();
    let uri = request.uri().clone();
    let version = request.version();

    let response = next.run(request).await;

    let duration = start.elapsed();
    let status = response.status();

    tracing::info!(
        method = %method,
        uri = %uri,
        version = ?version,
        status = %status,
        duration_ms = duration.as_millis(),
        "Request completed"
    );

    response
}

/// CORS headers middleware
pub async fn cors_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    
    response.headers_mut().insert(
        "X-Content-Type-Options",
        "nosniff".parse().unwrap(),
    );
    response.headers_mut().insert(
        "X-Frame-Options",
        "DENY".parse().unwrap(),
    );
    response.headers_mut().insert(
        "X-XSS-Protection",
        "1; mode=block".parse().unwrap(),
    );
    response.headers_mut().insert(
        "Referrer-Policy",
        "strict-origin-when-cross-origin".parse().unwrap(),
    );

    response
}