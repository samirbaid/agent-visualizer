//! Data models for the SDK
//!
//! These types match the backend API exactly.
//! We use the Builder pattern for constructing complex objects.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================
// AGENT STATUS
// ============================================

/// Possible states an agent can be in
///
/// ## Example
/// ```rust
/// use agent_visualizer_sdk::AgentStatus;
///
/// let status = AgentStatus::Active;
/// assert!(matches!(status, AgentStatus::Active));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AgentStatus {
    /// Agent is waiting for work
    #[default]
    Idle,
    /// Agent is actively working
    Active,
    /// Agent is waiting for another agent
    Waiting,
    /// Agent has finished its work
    Completed,
    /// Agent encountered an error
    Error,
}

// ============================================
// COMMUNICATION STATUS
// ============================================

/// Status of communication between two agents
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CommunicationStatus {
    /// Communication is happening now
    Active,
    /// No active communication
    #[default]
    Idle,
}

// ============================================
// AGENT
// ============================================

/// Represents a single agent in a project
///
/// Use `AgentBuilder` to construct an agent:
///
/// ```rust
/// use agent_visualizer_sdk::{AgentBuilder, AgentStatus};
///
/// let agent = AgentBuilder::new("dev", "Developer")
///     .status(AgentStatus::Active)
///     .task("Implementing login feature")
///     .progress(75)
///     .property("model", "claude-sonnet-4")
///     .property("ephemeral", false)
///     .build();
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    /// Unique identifier (e.g., "pm-agent", "dev-1")
    pub id: String,

    /// Human-readable name (e.g., "Product Manager")
    pub name: String,

    /// Current status
    pub status: AgentStatus,

    /// What the agent is currently working on
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_task: Option<String>,

    /// Progress percentage (0-100)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<u8>,

    /// Additional properties (model, ephemeral, etc.)
    #[serde(default)]
    pub properties: serde_json::Value,

    /// When this agent started its current task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
}

/// Builder for constructing Agent instances
///
/// ## Builder Pattern
///
/// The Builder pattern lets you construct objects step by step.
/// Each method returns `self` so you can chain calls.
///
/// ```rust
/// use agent_visualizer_sdk::{AgentBuilder, AgentStatus};
///
/// let agent = AgentBuilder::new("tester", "Tester")
///     .status(AgentStatus::Idle)
///     .build();
/// ```
#[derive(Debug, Clone)]
pub struct AgentBuilder {
    id: String,
    name: String,
    status: AgentStatus,
    current_task: Option<String>,
    progress: Option<u8>,
    properties: HashMap<String, serde_json::Value>,
    started_at: Option<DateTime<Utc>>,
}

impl AgentBuilder {
    /// Create a new agent builder
    ///
    /// # Arguments
    /// * `id` - Unique identifier for the agent
    /// * `name` - Human-readable name
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status: AgentStatus::Idle,
            current_task: None,
            progress: None,
            properties: HashMap::new(),
            started_at: None,
        }
    }

    /// Set the agent's status
    pub fn status(mut self, status: AgentStatus) -> Self {
        self.status = status;
        // Auto-set started_at when becoming active
        if status == AgentStatus::Active && self.started_at.is_none() {
            self.started_at = Some(Utc::now());
        }
        self
    }

    /// Set the current task description
    pub fn task(mut self, task: impl Into<String>) -> Self {
        self.current_task = Some(task.into());
        self
    }

    /// Set the progress percentage (0-100)
    pub fn progress(mut self, progress: u8) -> Self {
        self.progress = Some(progress.min(100));
        self
    }

    /// Add a property (key-value pair)
    ///
    /// Properties can be any JSON-serializable value.
    pub fn property<V: Serialize>(mut self, key: impl Into<String>, value: V) -> Self {
        if let Ok(json_value) = serde_json::to_value(value) {
            self.properties.insert(key.into(), json_value);
        }
        self
    }

    /// Set when the agent started its current task
    pub fn started_at(mut self, time: DateTime<Utc>) -> Self {
        self.started_at = Some(time);
        self
    }

    /// Build the Agent
    pub fn build(self) -> Agent {
        Agent {
            id: self.id,
            name: self.name,
            status: self.status,
            current_task: self.current_task,
            progress: self.progress,
            properties: serde_json::to_value(self.properties).unwrap_or_default(),
            started_at: self.started_at,
        }
    }
}

// ============================================
// COMMUNICATION
// ============================================

/// Represents communication between two agents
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

impl Communication {
    /// Create a new communication between two agents
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            status: CommunicationStatus::Idle,
            last_message: None,
            timestamp: None,
        }
    }

    /// Mark communication as active with a message
    pub fn active(mut self, message: impl Into<String>) -> Self {
        self.status = CommunicationStatus::Active;
        self.last_message = Some(message.into());
        self.timestamp = Some(Utc::now());
        self
    }

    /// Mark communication as idle
    pub fn idle(mut self) -> Self {
        self.status = CommunicationStatus::Idle;
        self
    }
}

// ============================================
// WORKFLOW
// ============================================

/// Describes the workflow pattern and agent connections
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Workflow {
    /// Pattern type: "sequential", "parallel", "hybrid"
    pub pattern: String,

    /// Edges define connections: [["agent-1", "agent-2"], ...]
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

/// Builder for constructing Workflow instances
#[derive(Debug, Clone, Default)]
pub struct WorkflowBuilder {
    pattern: String,
    edges: Vec<(String, String)>,
    current_phase: Option<String>,
    completed_phases: Vec<String>,
    pending_phases: Vec<String>,
}

impl WorkflowBuilder {
    /// Create a new workflow builder
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the workflow pattern
    pub fn pattern(mut self, pattern: impl Into<String>) -> Self {
        self.pattern = pattern.into();
        self
    }

    /// Create a sequential workflow: A -> B -> C -> ...
    pub fn sequential(agents: &[&str]) -> Self {
        let mut builder = Self::new().pattern("sequential");
        for window in agents.windows(2) {
            builder = builder.edge(window[0], window[1]);
        }
        builder
    }

    /// Add an edge (connection) between two agents
    pub fn edge(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.edges.push((from.into(), to.into()));
        self
    }

    /// Set the current phase
    pub fn current_phase(mut self, phase: impl Into<String>) -> Self {
        self.current_phase = Some(phase.into());
        self
    }

    /// Add a completed phase
    pub fn completed_phase(mut self, phase: impl Into<String>) -> Self {
        self.completed_phases.push(phase.into());
        self
    }

    /// Add a pending phase
    pub fn pending_phase(mut self, phase: impl Into<String>) -> Self {
        self.pending_phases.push(phase.into());
        self
    }

    /// Build the Workflow
    pub fn build(self) -> Workflow {
        Workflow {
            pattern: self.pattern,
            edges: self.edges.into_iter().map(|(a, b)| vec![a, b]).collect(),
            current_phase: self.current_phase,
            completed_phases: self.completed_phases,
            pending_phases: self.pending_phases,
        }
    }
}

// ============================================
// PROJECT
// ============================================

/// Project information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_at: Option<DateTime<Utc>>,
}

/// Complete project status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStatus {
    pub project: ProjectInfo,
    #[serde(default)]
    pub agents: Vec<Agent>,
    #[serde(default)]
    pub communications: Vec<Communication>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<Workflow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_updated: Option<DateTime<Utc>>,
}

// ============================================
// API TYPES
// ============================================

/// API response wrapper
#[derive(Debug, Deserialize)]
pub(crate) struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

/// Register response
#[derive(Debug, Deserialize)]
pub(crate) struct RegisterResponse {
    pub id: String,
    pub name: String,
    pub registered_at: DateTime<Utc>,
}
