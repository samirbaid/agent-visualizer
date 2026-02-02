//! # Agent Visualizer Backend
//!
//! This is the entry point for the Agentic Work Visualizer backend server.
//!
//! ## What this server does:
//! 1. Accepts project registrations via REST API
//! 2. Receives status updates from running agentic projects
//! 3. Broadcasts updates to dashboard clients via WebSocket
//! 4. Stores project data in an embedded database (sled)
//!
//! ## Architecture:
//! ```text
//!                    ┌──────────────┐
//!   Projects ──────→ │   REST API   │ ──────→ Database
//!                    └──────────────┘
//!                           │
//!                           ▼
//!                    ┌──────────────┐
//!   Dashboard ←───── │  WebSocket   │
//!                    └──────────────┘
//! ```
//!
//! ## Running:
//! ```bash
//! cargo run                    # Default: localhost:3001
//! PORT=8080 cargo run          # Custom port
//! RUST_LOG=debug cargo run     # With debug logging
//! ```

// ============================================
// MODULE DECLARATIONS
// ============================================

// `mod` tells Rust "there's a module here"
// Rust will look for:
//   - A file named `api.rs`, OR
//   - A directory named `api/` with `mod.rs` inside
mod api;
mod db;
mod models;
mod ws;

// ============================================
// IMPORTS
// ============================================

use api::{create_router, AppState};
use db::Registry;
use std::env;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use ws::{create_ws_router, WsBroadcaster};

// ============================================
// MAIN FUNCTION
// ============================================

/// Entry point for the server.
///
/// ## #[tokio::main]
/// This is a macro that sets up the Tokio async runtime.
/// Without it, you can't use `.await` in main().
///
/// It transforms this:
/// ```rust
/// #[tokio::main]
/// async fn main() {
///     // async code
/// }
/// ```
///
/// Into something like:
/// ```rust
/// fn main() {
///     tokio::runtime::Runtime::new()
///         .unwrap()
///         .block_on(async {
///             // async code
///         })
/// }
/// ```
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ----------------------------------------
    // SETUP LOGGING
    // ----------------------------------------

    // Initialize tracing subscriber for structured logging
    //
    // RUST_LOG environment variable controls log level:
    //   RUST_LOG=debug    - Show debug and above
    //   RUST_LOG=info     - Show info and above (default)
    //   RUST_LOG=warn     - Show warnings and errors only
    //
    // You can also be specific:
    //   RUST_LOG=agent_visualizer_backend=debug,tower_http=info
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agent_visualizer_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting Agent Visualizer Backend");

    // ----------------------------------------
    // CONFIGURATION
    // ----------------------------------------

    // Read port from environment or use default
    // `env::var` returns Result<String, VarError>
    // `unwrap_or_else` provides a default if the var isn't set
    let port = env::var("PORT").unwrap_or_else(|_| "3001".to_string());
    let addr = format!("0.0.0.0:{}", port);

    // Database path (could also be configurable)
    let db_path = env::var("DB_PATH").unwrap_or_else(|_| "./data/registry".to_string());

    // ----------------------------------------
    // INITIALIZE COMPONENTS
    // ----------------------------------------

    // Open the database
    // `?` propagates errors - if this fails, main() returns the error
    let registry = Registry::open(&db_path)?;
    tracing::info!("Database opened at: {}", db_path);

    // Create the WebSocket broadcaster
    // 100 = buffer size for messages in flight
    let broadcaster = WsBroadcaster::new(100);

    // Create shared application state
    let app_state = AppState::new(registry, broadcaster.clone());

    // ----------------------------------------
    // BUILD THE ROUTER
    // ----------------------------------------

    // CORS (Cross-Origin Resource Sharing)
    // This allows the frontend (running on a different port) to call our API
    //
    // In production, you'd want to be more restrictive:
    //   CorsLayer::new()
    //       .allow_origin("https://your-dashboard.com".parse::<HeaderValue>()?)
    //       .allow_methods([Method::GET, Method::POST])
    let cors = CorsLayer::new()
        .allow_origin(Any) // Allow any origin (permissive for development)
        .allow_methods(Any) // Allow any HTTP method
        .allow_headers(Any); // Allow any headers

    // Combine API routes and WebSocket routes
    //
    // `.merge()` combines two routers
    // `.layer()` adds middleware that wraps all routes
    let app = create_router(app_state)
        .merge(create_ws_router(broadcaster))
        .layer(cors);

    // ----------------------------------------
    // START THE SERVER
    // ----------------------------------------

    tracing::info!("Server listening on http://{}", addr);
    tracing::info!("API endpoints:");
    tracing::info!("  POST /api/register     - Register a project");
    tracing::info!("  POST /api/status       - Update project status");
    tracing::info!("  GET  /api/projects     - List all projects");
    tracing::info!("  GET  /api/projects/:id - Get single project");
    tracing::info!("  DELETE /api/projects/:id - Unregister project");
    tracing::info!("  GET  /ws/live          - WebSocket for real-time updates");
    tracing::info!("  GET  /health           - Health check");

    // Create a TCP listener
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    // Start serving requests
    // This runs forever until the server is stopped (Ctrl+C)
    axum::serve(listener, app).await?;

    Ok(())
}

// ============================================
// WALKTHROUGH: Request Flow
// ============================================
//
// Let's trace what happens when a project registers:
//
// 1. Project sends:
//    POST http://localhost:3001/api/register
//    Body: { "name": "My Project", "path": "/path/to/project" }
//
// 2. Axum receives the request:
//    - Matches route: /api/register -> register_project handler
//    - Extracts State(app_state)
//    - Extracts Json(request) by parsing the body
//
// 3. Handler runs (api/handlers.rs):
//    - Generates UUID for project
//    - Calls registry.register_project() to store in database
//    - Calls broadcaster.broadcast() to notify WebSocket clients
//    - Returns JSON response
//
// 4. If a dashboard is connected via WebSocket:
//    - Broadcaster sends WsMessage::ProjectRegistered to all subscribers
//    - Each WebSocket handler serializes and sends to their client
//    - Dashboard receives and updates UI
//
// ============================================
