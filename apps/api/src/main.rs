//! College LMS API Server
//! Main entry point for the Axum HTTP server

mod common;
pub use common::*;
mod handlers;
mod middleware;
mod routes;
mod state;

use crate::middleware::{cors_headers, request_logging, AuthMiddleware};
use crate::routes::*;
use crate::state::AppState;
use axum::{middleware::from_fn_with_state, response::Json, routing::get, routing::Router};
use config::AppConfig;
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;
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

    // Load configuration
    let settings = AppConfig::load().expect("Failed to load configuration");

    // Build the application router
    let app = build_app(settings.clone()).await;

    // Get bind address from config
    let addr = SocketAddr::from(([0, 0, 0, 0], settings.server.port));
    tracing::info!("Listening on {}", addr);

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await.expect("Server failed");
}

async fn build_app(settings: Settings) -> Router<AppState> {
    let app_state = crate::state::build_state(&settings)
        .await
        .expect("Failed to build application state");

    let auth_middleware =
        AuthMiddleware::new(app_state.jwt_service.clone(), app_state.token_store.clone());

    let protected_routes = Router::new()
        .nest("/users", user_routes())
        .nest("/students", student_routes())
        .nest("/enrollment-applications", enrollment_application_routes())
        .nest("/lecturers", lecturer_routes())
        .nest("/faculties", faculty_routes())
        .nest("/departments", department_routes())
        .nest("/programs", program_routes())
        .nest("/academic-years", academic_year_routes())
        .nest("/semesters", semester_routes())
        .nest("/courses", course_routes())
        .nest("/modules", module_routes())
        .nest("/lessons", lesson_routes())
        .nest("/materials", material_routes())
        .nest("/announcements", announcement_routes())
        .nest("/assignments", assignment_routes())
        .nest("/examinations", examination_routes())
        .nest("/quizzes", quiz_routes())
        .nest("/question-bank", question_bank_routes())
        .nest("/question-management", question_management_routes())
        .nest("/group-management", group_management_routes())
        .nest("/certificates", certificate_routes())
        .nest("/blogs", blog_routes())
        .nest("/deadlines", deadline_routes())
        .nest("/calendar", calendar_routes())
        .nest("/grades", grade_routes())
        .nest("/attendance", attendance_routes())
        .nest("/finance", finance_routes())
        .nest("/notifications", notification_routes())
        .nest("/files", file_routes())
        .nest("/discussions", discussion_routes())
        .nest("/instructor", instructor_communication_routes())
        .nest("/worker", worker_routes())
        .layer(from_fn_with_state(
            app_state.clone(),
            move |state, req, next| {
                auth_middleware.authenticate(state, req.headers().clone(), req, next)
            },
        ));

    let public_routes = Router::new()
        .route("/health", get(health_check))
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/refresh", post(handlers::auth::refresh_token))
        .route(
            "/auth/forgot-password",
            post(handlers::auth::forgot_password),
        )
        .route("/auth/reset-password", post(handlers::auth::reset_password))
        .route("/auth/verify-email", post(handlers::auth::verify_email));

    Router::new()
        .route("/", get(root))
        .nest("/api/v1", public_routes)
        .nest("/api/v1", protected_routes)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(from_fn_with_state(app_state.clone(), request_logging))
                .layer(from_fn(cors_headers))
                .layer(CorsLayer::permissive()),
        )
        .with_state(app_state)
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
