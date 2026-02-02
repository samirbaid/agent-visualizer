//! # API Handlers
//!
//! Handler functions that process incoming HTTP requests.
//!
//! ## Anatomy of a Handler:
//! ```rust
//! async fn handler_name(
//!     State(state): State<AppState>,  // Extract shared state
//!     Json(body): Json<RequestType>,  // Extract JSON body
//!     Path(id): Path<String>,         // Extract path parameter
//! ) -> impl IntoResponse {            // Return something that becomes HTTP response
//!     // ... logic ...
//!     Json(response_data)             // Return JSON
//! }
//! ```
//!
//! ## Extractors (order matters!):
//! Axum extracts in order. Body extractors (like Json) should come last
//! because they consume the request body.

use crate::api::AppState;
use crate::models::{
    ApiResponse, ProjectStatus, RegisterProjectRequest, RegisterProjectResponse, WsMessage,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

// ============================================
// HEALTH CHECK
// ============================================

/// Simple health check endpoint.
///
/// Returns 200 OK if the server is running.
/// Useful for load balancers and monitoring.
pub async fn health_check() -> impl IntoResponse {
    // A simple string becomes a 200 OK response with text/plain body
    "OK"
}

// ============================================
// PROJECT REGISTRATION
// ============================================

/// Register a new project with the registry.
///
/// ## Request:
/// ```json
/// POST /api/register
/// {
///   "name": "My Project",
///   "path": "/path/to/project",
///   "id": "optional-custom-id"
/// }
/// ```
///
/// ## Response:
/// ```json
/// {
///   "success": true,
///   "data": {
///     "id": "generated-uuid",
///     "name": "My Project",
///     "registered_at": "2024-01-15T10:30:00Z"
///   }
/// }
/// ```
pub async fn register_project(
    // State<T> extracts our shared AppState
    State(state): State<AppState>,
    // Json<T> parses the request body as JSON into our struct
    Json(request): Json<RegisterProjectRequest>,
) -> impl IntoResponse {
    // Generate ID if not provided
    // `unwrap_or_else` runs the closure only if the Option is None
    let id = request
        .id
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    // Check if project already exists
    match state.registry.project_exists(&id) {
        Ok(true) => {
            // Return 409 Conflict
            return (
                StatusCode::CONFLICT,
                Json(ApiResponse::<()>::error(format!(
                    "Project with ID '{}' already exists",
                    id
                ))),
            )
                .into_response();
        }
        Ok(false) => {} // Continue with registration
        Err(e) => {
            // Database error
            tracing::error!("Database error checking project existence: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error("Database error")),
            )
                .into_response();
        }
    }

    // Register the project
    match state.registry.register_project(&id, &request.name, &request.path) {
        Ok(info) => {
            // Broadcast to WebSocket clients
            let message = WsMessage::ProjectRegistered {
                project: info.clone(),
            };
            state.broadcaster.broadcast(message);

            // Return success response
            let response = RegisterProjectResponse {
                id: info.id,
                name: info.name,
                registered_at: info.registered_at.unwrap_or_else(Utc::now),
            };

            (StatusCode::CREATED, Json(ApiResponse::success(response))).into_response()
        }
        Err(e) => {
            tracing::error!("Failed to register project: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error(format!(
                    "Failed to register project: {}",
                    e
                ))),
            )
                .into_response()
        }
    }
}

// ============================================
// STATUS UPDATE
// ============================================

/// Update a project's status (agent states, communications, etc.)
///
/// This is the main endpoint that running projects call to report their state.
///
/// ## Request:
/// ```json
/// POST /api/status
/// {
///   "project": { "id": "...", "name": "...", "path": "..." },
///   "agents": [...],
///   "communications": [...],
///   "workflow": {...}
/// }
/// ```
pub async fn update_status(
    State(state): State<AppState>,
    Json(mut status): Json<ProjectStatus>,
) -> impl IntoResponse {
    // Update the timestamp
    status.last_updated = Some(Utc::now());

    let project_id = status.project.id.clone();

    // Verify project exists
    match state.registry.project_exists(&project_id) {
        Ok(false) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ApiResponse::<()>::error(format!(
                    "Project '{}' not registered. Call /api/register first.",
                    project_id
                ))),
            )
                .into_response();
        }
        Ok(true) => {}
        Err(e) => {
            tracing::error!("Database error: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error("Database error")),
            )
                .into_response();
        }
    }

    // Update in database
    match state.registry.update_status(&status) {
        Ok(()) => {
            // Broadcast update to all WebSocket clients
            let message = WsMessage::ProjectUpdated {
                project: status.clone(),
            };
            state.broadcaster.broadcast(message);

            (
                StatusCode::OK,
                Json(ApiResponse::success(serde_json::json!({
                    "updated": true,
                    "project_id": project_id
                }))),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("Failed to update status: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error(format!("Failed to update: {}", e))),
            )
                .into_response()
        }
    }
}

// ============================================
// LIST PROJECTS
// ============================================

/// List all registered projects and their current status.
///
/// ## Response:
/// ```json
/// {
///   "success": true,
///   "data": [
///     { "project": {...}, "agents": [...], ... },
///     { "project": {...}, "agents": [...], ... }
///   ]
/// }
/// ```
pub async fn list_projects(State(state): State<AppState>) -> impl IntoResponse {
    match state.registry.list_projects() {
        Ok(projects) => Json(ApiResponse::success(projects)).into_response(),
        Err(e) => {
            tracing::error!("Failed to list projects: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error("Failed to list projects")),
            )
                .into_response()
        }
    }
}

// ============================================
// GET SINGLE PROJECT
// ============================================

/// Get a single project's status by ID.
///
/// ## Path Parameter:
/// The `{id}` in the route becomes a `Path<String>` extractor.
///
/// Example: GET /api/projects/my-project-123
pub async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>, // Extracts the {id} from the URL
) -> impl IntoResponse {
    match state.registry.get_project(&id) {
        Ok(Some(status)) => Json(ApiResponse::success(status)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error(format!("Project '{}' not found", id))),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("Failed to get project: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error("Database error")),
            )
                .into_response()
        }
    }
}

// ============================================
// UNREGISTER PROJECT
// ============================================

/// Unregister (delete) a project from the registry.
///
/// Example: DELETE /api/projects/my-project-123
pub async fn unregister_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.registry.unregister_project(&id) {
        Ok(Some(_)) => {
            // Broadcast to WebSocket clients
            let message = WsMessage::ProjectUnregistered {
                project_id: id.clone(),
            };
            state.broadcaster.broadcast(message);

            Json(ApiResponse::success(serde_json::json!({
                "deleted": true,
                "project_id": id
            })))
            .into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error(format!("Project '{}' not found", id))),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("Failed to unregister project: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::<()>::error("Failed to unregister project")),
            )
                .into_response()
        }
    }
}
