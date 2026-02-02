//! # Agent Visualizer SDK
//!
//! A Rust SDK for registering agentic projects with the Agent Visualizer dashboard.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use agent_visualizer_sdk::{VisualizerClient, AgentBuilder, AgentStatus};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create a client connected to the visualizer server
//!     let client = VisualizerClient::new("http://localhost:3001");
//!
//!     // Register your project
//!     let project_id = client
//!         .register("My Agentic Project", "/path/to/project")
//!         .await?;
//!
//!     // Define your agents
//!     let pm_agent = AgentBuilder::new("pm", "Product Manager")
//!         .status(AgentStatus::Active)
//!         .task("Writing user stories")
//!         .progress(50)
//!         .property("model", "claude-sonnet-4")
//!         .build();
//!
//!     // Update the visualizer with current status
//!     client.update_agent(&project_id, pm_agent).await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Features
//!
//! - **Simple API**: Register, update, and unregister with a few method calls
//! - **Builder Pattern**: Construct agents and workflows fluently
//! - **Async**: Built on tokio for non-blocking operations
//! - **Type Safe**: Rust's type system prevents invalid states

mod models;
mod client;
mod error;

// Re-export main types for easy access
pub use client::VisualizerClient;
pub use models::{
    Agent, AgentBuilder, AgentStatus,
    Communication, CommunicationStatus,
    Workflow, WorkflowBuilder,
    ProjectStatus,
};
pub use error::{SdkError, SdkResult};
