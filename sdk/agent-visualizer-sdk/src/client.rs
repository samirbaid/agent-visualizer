//! HTTP Client for the Agent Visualizer API
//!
//! This module provides the main client for interacting with the server.

use crate::error::{SdkError, SdkResult};
use crate::models::{
    Agent, ApiResponse, Communication, ProjectInfo, ProjectStatus, RegisterResponse, Workflow,
};
use chrono::Utc;
use reqwest::Client;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Client for the Agent Visualizer server
///
/// This is the main entry point for the SDK. It manages:
/// - HTTP connections to the server
/// - Project registration and updates
/// - Local state caching for updates
///
/// ## Example
///
/// ```rust,no_run
/// use agent_visualizer_sdk::{VisualizerClient, AgentBuilder, AgentStatus};
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     // Create client
///     let client = VisualizerClient::new("http://localhost:3001");
///
///     // Register project
///     let project_id = client.register("My Project", "/path").await?;
///
///     // Update agent status
///     let agent = AgentBuilder::new("pm", "Product Manager")
///         .status(AgentStatus::Active)
///         .task("Writing requirements")
///         .build();
///
///     client.update_agent(&project_id, agent).await?;
///
///     Ok(())
/// }
/// ```
///
/// ## Thread Safety
///
/// The client is thread-safe and can be shared across async tasks:
///
/// ```rust,no_run
/// use agent_visualizer_sdk::VisualizerClient;
/// use std::sync::Arc;
///
/// #[tokio::main]
/// async fn main() {
///     let client = Arc::new(VisualizerClient::new("http://localhost:3001"));
///
///     // Clone Arc to share across tasks
///     let client1 = client.clone();
///     let client2 = client.clone();
///
///     tokio::spawn(async move {
///         // Use client1
///     });
///
///     tokio::spawn(async move {
///         // Use client2
///     });
/// }
/// ```
#[derive(Debug)]
pub struct VisualizerClient {
    /// Base URL of the visualizer server
    base_url: String,

    /// HTTP client (reuses connections)
    http_client: Client,

    /// Cached project state for incremental updates
    /// Using Arc<RwLock<_>> for thread-safe interior mutability
    state: Arc<RwLock<Option<ProjectStatus>>>,
}

impl VisualizerClient {
    /// Create a new client connected to the given server URL
    ///
    /// # Arguments
    /// * `base_url` - The base URL of the visualizer server (e.g., "http://localhost:3001")
    ///
    /// # Example
    /// ```rust
    /// use agent_visualizer_sdk::VisualizerClient;
    ///
    /// let client = VisualizerClient::new("http://localhost:3001");
    /// ```
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http_client: Client::new(),
            state: Arc::new(RwLock::new(None)),
        }
    }

    /// Create a new client with a custom HTTP client
    ///
    /// Useful for configuring timeouts, TLS, etc.
    pub fn with_client(base_url: impl Into<String>, http_client: Client) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http_client,
            state: Arc::new(RwLock::new(None)),
        }
    }

    // ========================================
    // REGISTRATION
    // ========================================

    /// Register a new project with the visualizer
    ///
    /// # Arguments
    /// * `name` - Human-readable project name
    /// * `path` - File system path to the project
    ///
    /// # Returns
    /// The assigned project ID (UUID)
    ///
    /// # Example
    /// ```rust,no_run
    /// # use agent_visualizer_sdk::VisualizerClient;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = VisualizerClient::new("http://localhost:3001");
    /// let project_id = client.register("My Project", "/home/user/my-project").await?;
    /// println!("Registered with ID: {}", project_id);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn register(&self, name: impl Into<String>, path: impl Into<String>) -> SdkResult<String> {
        self.register_with_id(None, name, path).await
    }

    /// Register with a specific project ID
    ///
    /// Use this if you want to control the project ID (e.g., for idempotent registration).
    pub async fn register_with_id(
        &self,
        id: Option<String>,
        name: impl Into<String>,
        path: impl Into<String>,
    ) -> SdkResult<String> {
        let name = name.into();
        let path = path.into();

        let body = serde_json::json!({
            "name": name,
            "path": path,
            "id": id,
        });

        let response = self
            .http_client
            .post(format!("{}/api/register", self.base_url))
            .json(&body)
            .send()
            .await?;

        let api_response: ApiResponse<RegisterResponse> = response.json().await?;

        if api_response.success {
            if let Some(data) = api_response.data {
                // Initialize local state
                let mut state = self.state.write().await;
                *state = Some(ProjectStatus {
                    project: ProjectInfo {
                        id: data.id.clone(),
                        name,
                        path,
                        registered_at: Some(data.registered_at),
                    },
                    agents: vec![],
                    communications: vec![],
                    workflow: None,
                    last_updated: Some(Utc::now()),
                });

                Ok(data.id)
            } else {
                Err(SdkError::ServerError("No data in response".to_string()))
            }
        } else {
            let error_msg = api_response.error.unwrap_or_else(|| "Unknown error".to_string());
            if error_msg.contains("already exists") {
                Err(SdkError::ProjectAlreadyExists(error_msg))
            } else {
                Err(SdkError::ServerError(error_msg))
            }
        }
    }

    /// Unregister a project from the visualizer
    pub async fn unregister(&self, project_id: &str) -> SdkResult<()> {
        let response = self
            .http_client
            .delete(format!("{}/api/projects/{}", self.base_url, project_id))
            .send()
            .await?;

        let api_response: ApiResponse<serde_json::Value> = response.json().await?;

        if api_response.success {
            // Clear local state
            let mut state = self.state.write().await;
            *state = None;
            Ok(())
        } else {
            let error_msg = api_response.error.unwrap_or_else(|| "Unknown error".to_string());
            if error_msg.contains("not found") {
                Err(SdkError::ProjectNotFound(project_id.to_string()))
            } else {
                Err(SdkError::ServerError(error_msg))
            }
        }
    }

    // ========================================
    // AGENT UPDATES
    // ========================================

    /// Update a single agent's status
    ///
    /// This updates the agent in the local cache and sends the full status to the server.
    ///
    /// # Example
    /// ```rust,no_run
    /// # use agent_visualizer_sdk::{VisualizerClient, AgentBuilder, AgentStatus};
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = VisualizerClient::new("http://localhost:3001");
    /// let project_id = client.register("Project", "/path").await?;
    ///
    /// // Update agent
    /// let agent = AgentBuilder::new("dev", "Developer")
    ///     .status(AgentStatus::Active)
    ///     .task("Implementing feature X")
    ///     .progress(30)
    ///     .build();
    ///
    /// client.update_agent(&project_id, agent).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn update_agent(&self, project_id: &str, agent: Agent) -> SdkResult<()> {
        let mut state = self.state.write().await;

        let status = state.as_mut().ok_or_else(|| {
            SdkError::InvalidInput("Project not registered. Call register() first.".to_string())
        })?;

        // Update or add the agent
        if let Some(existing) = status.agents.iter_mut().find(|a| a.id == agent.id) {
            *existing = agent;
        } else {
            status.agents.push(agent);
        }

        status.last_updated = Some(Utc::now());

        // Send to server
        self.send_status(project_id, status.clone()).await
    }

    /// Update multiple agents at once
    pub async fn update_agents(&self, project_id: &str, agents: Vec<Agent>) -> SdkResult<()> {
        let mut state = self.state.write().await;

        let status = state.as_mut().ok_or_else(|| {
            SdkError::InvalidInput("Project not registered. Call register() first.".to_string())
        })?;

        for agent in agents {
            if let Some(existing) = status.agents.iter_mut().find(|a| a.id == agent.id) {
                *existing = agent;
            } else {
                status.agents.push(agent);
            }
        }

        status.last_updated = Some(Utc::now());

        self.send_status(project_id, status.clone()).await
    }

    // ========================================
    // COMMUNICATION UPDATES
    // ========================================

    /// Update communication between agents
    pub async fn update_communication(
        &self,
        project_id: &str,
        communication: Communication,
    ) -> SdkResult<()> {
        let mut state = self.state.write().await;

        let status = state.as_mut().ok_or_else(|| {
            SdkError::InvalidInput("Project not registered. Call register() first.".to_string())
        })?;

        // Update or add the communication
        if let Some(existing) = status
            .communications
            .iter_mut()
            .find(|c| c.from == communication.from && c.to == communication.to)
        {
            *existing = communication;
        } else {
            status.communications.push(communication);
        }

        status.last_updated = Some(Utc::now());

        self.send_status(project_id, status.clone()).await
    }

    // ========================================
    // WORKFLOW UPDATES
    // ========================================

    /// Set the workflow for the project
    pub async fn set_workflow(&self, project_id: &str, workflow: Workflow) -> SdkResult<()> {
        let mut state = self.state.write().await;

        let status = state.as_mut().ok_or_else(|| {
            SdkError::InvalidInput("Project not registered. Call register() first.".to_string())
        })?;

        status.workflow = Some(workflow);
        status.last_updated = Some(Utc::now());

        self.send_status(project_id, status.clone()).await
    }

    // ========================================
    // FULL STATUS UPDATE
    // ========================================

    /// Send the complete project status to the server
    ///
    /// Use this when you want to set everything at once.
    pub async fn send_full_status(&self, status: ProjectStatus) -> SdkResult<()> {
        let project_id = status.project.id.clone();

        // Update local cache
        {
            let mut state = self.state.write().await;
            *state = Some(status.clone());
        }

        self.send_status(&project_id, status).await
    }

    // ========================================
    // INTERNAL HELPERS
    // ========================================

    /// Send status update to server
    async fn send_status(&self, project_id: &str, mut status: ProjectStatus) -> SdkResult<()> {
        // Ensure project ID matches
        status.project.id = project_id.to_string();
        status.last_updated = Some(Utc::now());

        let response = self
            .http_client
            .post(format!("{}/api/status", self.base_url))
            .json(&status)
            .send()
            .await?;

        let api_response: ApiResponse<serde_json::Value> = response.json().await?;

        if api_response.success {
            Ok(())
        } else {
            let error_msg = api_response.error.unwrap_or_else(|| "Unknown error".to_string());
            if error_msg.contains("not registered") || error_msg.contains("not found") {
                Err(SdkError::ProjectNotFound(project_id.to_string()))
            } else {
                Err(SdkError::ServerError(error_msg))
            }
        }
    }
}

impl Clone for VisualizerClient {
    fn clone(&self) -> Self {
        Self {
            base_url: self.base_url.clone(),
            http_client: self.http_client.clone(),
            state: self.state.clone(),
        }
    }
}
