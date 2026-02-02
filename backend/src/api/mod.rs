//! # API Module
//!
//! This module defines the REST API endpoints using Axum.
//!
//! ## Axum Basics:
//! - Routes map URLs to handler functions
//! - Handlers are async functions that return responses
//! - Extractors pull data from requests (JSON body, path params, etc.)
//! - State is shared across all handlers
//!
//! ## Key Concepts:
//! - `Router` - Collects all routes
//! - `State<T>` - Extracts shared application state
//! - `Json<T>` - Extracts/returns JSON bodies
//! - `Path<T>` - Extracts URL path parameters

mod handlers;

use crate::db::Registry;
use crate::ws::WsBroadcaster;
use axum::{
    routing::{delete, get, post},
    Router,
};
use std::sync::Arc;

// ============================================
// APPLICATION STATE
// ============================================

/// Shared state available to all handlers.
///
/// ## Why Arc?
/// Axum handlers run concurrently across threads.
/// `Arc` (Atomic Reference Counted) allows multiple threads to share ownership.
///
/// ## Why is Clone derived?
/// Axum requires state to be `Clone`. Arc::clone() is cheap - it just
/// increments a counter, it doesn't copy the underlying data.
#[derive(Clone)]
pub struct AppState {
    /// Database for project registry
    pub registry: Registry,

    /// WebSocket broadcaster for sending updates to all connected clients
    pub broadcaster: WsBroadcaster,
}

impl AppState {
    pub fn new(registry: Registry, broadcaster: WsBroadcaster) -> Self {
        Self {
            registry,
            broadcaster,
        }
    }
}

// ============================================
// ROUTER SETUP
// ============================================

/// Create the API router with all endpoints.
///
/// ## Route Syntax:
/// - `get(handler)` - Handle GET requests
/// - `post(handler)` - Handle POST requests
/// - `.route("/path", method(handler))` - Add a route
/// - `.nest("/prefix", router)` - Mount a sub-router with prefix
///
/// ## Example URL -> Handler:
/// - GET  /api/projects       -> list_projects
/// - POST /api/register       -> register_project
/// - POST /api/status         -> update_status
/// - GET  /api/projects/:id   -> get_project
pub fn create_router(state: AppState) -> Router {
    // Create the API sub-router
    let api_routes = Router::new()
        // Project listing
        .route("/projects", get(handlers::list_projects))
        // Project registration
        .route("/register", post(handlers::register_project))
        // Status updates from projects
        .route("/status", post(handlers::update_status))
        // Single project operations
        .route(
            "/projects/{id}", // {id} is a path parameter
            get(handlers::get_project).delete(handlers::unregister_project),
        );

    // Create the main router
    Router::new()
        // Mount API routes under /api prefix
        .nest("/api", api_routes)
        // Health check endpoint (useful for monitoring)
        .route("/health", get(handlers::health_check))
        // Attach shared state to all routes
        .with_state(state)
}
