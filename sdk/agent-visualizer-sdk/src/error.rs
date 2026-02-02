//! Error types for the SDK
//!
//! This module defines all errors that can occur when using the SDK.

use thiserror::Error;

/// All possible errors from the SDK
///
/// ## Error Handling in Rust
///
/// Rust uses `Result<T, E>` for operations that can fail.
/// The `thiserror` crate makes defining custom errors easy.
///
/// ```rust
/// use agent_visualizer_sdk::{VisualizerClient, SdkError};
///
/// async fn example() {
///     let client = VisualizerClient::new("http://localhost:3001");
///
///     match client.register("Project", "/path").await {
///         Ok(id) => println!("Registered with ID: {}", id),
///         Err(SdkError::ConnectionFailed(msg)) => {
///             eprintln!("Could not connect: {}", msg);
///         }
///         Err(e) => eprintln!("Other error: {}", e),
///     }
/// }
/// ```
#[derive(Error, Debug)]
pub enum SdkError {
    /// Failed to connect to the visualizer server
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),

    /// HTTP request failed
    #[error("Request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),

    /// Server returned an error response
    #[error("Server error: {0}")]
    ServerError(String),

    /// Failed to serialize/deserialize JSON
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// Project not found
    #[error("Project not found: {0}")]
    ProjectNotFound(String),

    /// Project already exists
    #[error("Project already exists: {0}")]
    ProjectAlreadyExists(String),

    /// Invalid input provided
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

/// Convenient Result type alias for SDK operations
///
/// Instead of writing `Result<T, SdkError>` everywhere,
/// we can write `SdkResult<T>`.
pub type SdkResult<T> = Result<T, SdkError>;
