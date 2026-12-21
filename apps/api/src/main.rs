//! College LMS API Server
//! Main entry point for the Axum HTTP server

use application::services::*;
use axum::{
    routing::Router,
    response::Json,
    routing::get,
    routing::post,
};
use serde_json::json;
use std::net::SocketAddr;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting College LMS API server...");

    // Build the application router
    let app = build_app();

    // Get bind address
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr).await
        .expect("Failed to bind to address");
    
    tracing::info!("Server listening on {}", addr);
    
    axum::serve(listener, app).await.expect("Server failed");
}

fn build_app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/api/health", get(health_check))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/register", post(auth::register))
        .route("/api/courses", get(application::services::course::list_courses))
        .route("/api/courses/:id", get(crate::services::course::get_course))
        .route("/api/discussions", get(crate::services::discussion::list_threads))
        .route("/api/discussions", post(crate::services::discussion::create_thread))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive())
        )
}

async fn root() -> Json<serde_json::Value> {
    Json(json!({
        "name": "College LMS API",
        "version": "1.0.0",
        "status": "running",
    }))
}

async fn health_check() -> Json<serde_json::Value> {
    Json(json!({
        "status": "healthy",
        "service": "college-lms-api",
        "timestamp": chrono::Utc::now().to_rfc3339(),
    }))
}