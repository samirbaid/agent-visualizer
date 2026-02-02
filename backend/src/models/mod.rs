//! # Models Module
//!
//! This module defines all the data structures (types) used in our application.
//! In Rust, we use `struct` for data and `enum` for variants.
//!
//! ## Key Rust Concepts Used Here:
//! - `#[derive(...)]` - Auto-generates implementations of traits
//! - `serde` - Serialization/deserialization (JSON <-> Rust structs)
//! - `Option<T>` - A value that might be missing (like null, but safe)
//! - `Vec<T>` - A growable array/list

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ============================================
// AGENT STATUS
// ============================================

/// Represents the current state of an agent.
///
/// In Rust, enums can have different variants, each potentially holding data.
/// This is more powerful than enums in most languages!
///
/// ## Example:
/// ```rust
/// let status = AgentStatus::Active;
/// match status {
///     AgentStatus::Idle => println!("Waiting"),
///     AgentStatus::Active => println!("Working"),
///     // ... handle other cases
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")] // JSON will use "idle", "active", etc.
pub enum AgentStatus {
    Idle,
    Active,
    Waiting,
    Completed,
    Error,
}

// `impl` block adds methods to a type (like methods in a class)
impl AgentStatus {
    /// Check if the agent is currently doing work
    pub fn is_working(&self) -> bool {
        // `matches!` is a macro that returns true if the pattern matches
        matches!(self, AgentStatus::Active | AgentStatus::Waiting)
    }
}

// ============================================
// COMMUNICATION STATUS
// ============================================

/// Status of communication between two agents
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CommunicationStatus {
    Active,
    Idle,
}

// ============================================
// AGENT
// ============================================

/// Represents a single agent in a project.
///
/// ## Derive Macros Explained:
/// - `Debug` - Allows printing with `{:?}` for debugging
/// - `Clone` - Allows creating a copy with `.clone()`
/// - `Serialize` - Converts to JSON (outgoing)
/// - `Deserialize` - Parses from JSON (incoming)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    /// Unique identifier for this agent (e.g., "pm-agent")
    pub id: String,

    /// Human-readable name (e.g., "Product Manager")
    pub name: String,

    /// Current status of the agent
    pub status: AgentStatus,

    /// What the agent is currently working on
    /// `Option<String>` means this field might be missing (None) or present (Some("task"))
    #[serde(skip_serializing_if = "Option::is_none")] // Don't include in JSON if None
    pub current_task: Option<String>,

    /// Progress percentage (0-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>, // u8 = unsigned 8-bit integer (0-255)

    /// Additional properties (model, ephemeral, etc.)
    /// Using serde_json::Value allows any JSON structure
    #[serde(default)] // Use default (empty object) if missing
    pub properties: serde_json::Value,

    /// When this agent started its current task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
}

// ============================================
// COMMUNICATION
// ============================================

/// Represents communication/handoff between two agents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Communication {
    /// Source agent ID
    pub from: String,

    /// Destination agent ID
    pub to: String,

    /// Is communication currently happening?
    pub status: CommunicationStatus,

    /// Last message passed between agents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message: Option<String>,

    /// When this communication last occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<DateTime<Utc>>,
}

// ============================================
// WORKFLOW
// ============================================

/// Describes the workflow pattern and agent connections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    /// Pattern type: "sequential", "parallel", "hybrid"
    pub pattern: String,

    /// Edges define connections: [["agent-1", "agent-2"], ["agent-2", "agent-3"]]
    /// This creates: agent-1 -> agent-2 -> agent-3
    pub edges: Vec<Vec<String>>,

    /// Current phase of the workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_phase: Option<String>,

    /// Completed phases
    #[serde(default)]
    pub completed_phases: Vec<String>,

    /// Pending phases
    #[serde(default)]
    pub pending_phases: Vec<String>,
}

// ============================================
// PROJECT
// ============================================

/// Core project information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    /// Unique project identifier (UUID)
    pub id: String,

    /// Human-readable project name
    pub name: String,

    /// File system path to the project
    pub path: String,

    /// When the project was registered
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_at: Option<DateTime<Utc>>,
}

/// Complete project status including all agents and communications
///
/// This is the main data structure that projects send to us.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStatus {
    /// Project information
    pub project: ProjectInfo,

    /// All agents in this project
    #[serde(default)]
    pub agents: Vec<Agent>,

    /// Communications between agents
    #[serde(default)]
    pub communications: Vec<Communication>,

    /// Workflow definition
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<Workflow>,

    /// When this status was last updated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<DateTime<Utc>>,
}

// ============================================
// API REQUEST/RESPONSE TYPES
// ============================================

/// Request body for registering a new project
#[derive(Debug, Deserialize)]
pub struct RegisterProjectRequest {
    pub name: String,
    pub path: String,
    /// Optional: provide your own ID, otherwise one will be generated
    pub id: Option<String>,
}

/// Response after registering a project
#[derive(Debug, Serialize)]
pub struct RegisterProjectResponse {
    pub id: String,
    pub name: String,
    pub registered_at: DateTime<Utc>,
}

/// Generic API response wrapper
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

// Helper methods for ApiResponse
impl<T: Serialize> ApiResponse<T> {
    /// Create a success response with data
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    /// Create an error response
    pub fn error(message: impl Into<String>) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

// ============================================
// WEBSOCKET MESSAGES
// ============================================

/// Messages sent over WebSocket to dashboard clients
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsMessage {
    /// A project's status was updated
    ProjectUpdated { project: ProjectStatus },

    /// A new project was registered
    ProjectRegistered { project: ProjectInfo },

    /// A project was unregistered
    ProjectUnregistered { project_id: String },

    /// Initial state when connecting
    InitialState { projects: Vec<ProjectStatus> },

    /// Error message
    Error { message: String },
}
