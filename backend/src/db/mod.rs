//! # Database Module
//!
//! This module handles all database operations using `sled` - an embedded key-value store.
//!
//! ## What is sled?
//! - Embedded database (no separate server needed, like SQLite)
//! - Key-Value store (like a persistent HashMap)
//! - Pure Rust, crash-safe, concurrent
//!
//! ## Key Rust Concepts Here:
//! - `Result<T, E>` - Operations that can fail
//! - `Arc` - Atomic Reference Counting (shared ownership across threads)
//! - `impl Trait` - Return types that implement a trait

use crate::models::{ProjectInfo, ProjectStatus};
use chrono::Utc;
use sled::Db;
use std::sync::Arc;
use thiserror::Error;

// ============================================
// CUSTOM ERROR TYPE
// ============================================

/// Custom error type for database operations.
///
/// `thiserror` crate makes defining errors easy.
/// Each variant automatically implements `Display` using the message.
#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database error: {0}")]
    Sled(#[from] sled::Error), // #[from] auto-implements conversion from sled::Error

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Project not found: {0}")]
    NotFound(String),
}

// Type alias for cleaner function signatures
// Instead of `Result<T, DbError>` we can write `DbResult<T>`
pub type DbResult<T> = Result<T, DbError>;

// ============================================
// DATABASE WRAPPER
// ============================================

/// Wrapper around sled database with our application-specific methods.
///
/// ## Why wrap the database?
/// - Encapsulate serialization/deserialization
/// - Provide domain-specific methods
/// - Easier to mock for testing
///
/// ## Clone is cheap!
/// `Db` internally uses `Arc`, so cloning just increments a counter.
#[derive(Clone)]
pub struct Registry {
    /// The sled database instance
    db: Db,
}

impl Registry {
    /// Open or create the database at the given path.
    ///
    /// ## Example:
    /// ```rust
    /// let registry = Registry::open("./data/registry")?;
    /// ```
    ///
    /// ## What happens:
    /// - If the directory doesn't exist, it's created
    /// - If data exists, it's loaded
    /// - If data is corrupted, sled tries to recover
    pub fn open(path: &str) -> DbResult<Self> {
        // `?` operator: if this returns Err, return early with that error
        // if it returns Ok(value), unwrap and continue
        let db = sled::open(path)?;

        tracing::info!("Database opened at: {}", path);

        Ok(Self { db })
    }

    /// Open an in-memory database (useful for testing)
    pub fn open_temporary() -> DbResult<Self> {
        let config = sled::Config::new().temporary(true);
        let db = config.open()?;
        Ok(Self { db })
    }

    // ----------------------------------------
    // PROJECT OPERATIONS
    // ----------------------------------------

    /// Register a new project and return its info.
    ///
    /// ## How sled stores data:
    /// - Keys and values are byte arrays (`&[u8]`)
    /// - We serialize our structs to JSON bytes
    /// - Key = project ID, Value = ProjectStatus JSON
    pub fn register_project(&self, id: &str, name: &str, path: &str) -> DbResult<ProjectInfo> {
        let now = Utc::now();

        let project_info = ProjectInfo {
            id: id.to_string(),
            name: name.to_string(),
            path: path.to_string(),
            registered_at: Some(now),
        };

        // Create initial status with empty agents
        let status = ProjectStatus {
            project: project_info.clone(),
            agents: vec![],
            communications: vec![],
            workflow: None,
            last_updated: Some(now),
        };

        // Serialize to JSON bytes
        let value = serde_json::to_vec(&status)?;

        // Insert into database
        // Key is the project ID as bytes
        self.db.insert(id.as_bytes(), value)?;

        // Flush to ensure data is persisted
        // (sled batches writes for performance, flush forces immediate write)
        self.db.flush()?;

        tracing::info!("Registered project: {} ({})", name, id);

        Ok(project_info)
    }

    /// Get a project's current status by ID.
    ///
    /// Returns `None` if the project doesn't exist.
    pub fn get_project(&self, id: &str) -> DbResult<Option<ProjectStatus>> {
        // .get() returns Option<IVec> where IVec is sled's byte vector type
        match self.db.get(id.as_bytes())? {
            Some(bytes) => {
                // Deserialize from JSON bytes
                let status: ProjectStatus = serde_json::from_slice(&bytes)?;
                Ok(Some(status))
            }
            None => Ok(None),
        }
    }

    /// Get a project or return NotFound error.
    ///
    /// Use this when the project MUST exist.
    pub fn get_project_or_error(&self, id: &str) -> DbResult<ProjectStatus> {
        self.get_project(id)?
            .ok_or_else(|| DbError::NotFound(id.to_string()))
    }

    /// Update a project's status.
    ///
    /// This replaces the entire status - make sure to include all data!
    pub fn update_status(&self, status: &ProjectStatus) -> DbResult<()> {
        let id = &status.project.id;

        // Verify project exists first
        if self.db.get(id.as_bytes())?.is_none() {
            return Err(DbError::NotFound(id.clone()));
        }

        // Serialize and store
        let value = serde_json::to_vec(status)?;
        self.db.insert(id.as_bytes(), value)?;
        self.db.flush()?;

        tracing::debug!("Updated status for project: {}", id);

        Ok(())
    }

    /// List all registered projects.
    ///
    /// ## Iterator Pattern
    /// sled returns an iterator over all key-value pairs.
    /// We use `.filter_map()` to handle potential errors gracefully.
    pub fn list_projects(&self) -> DbResult<Vec<ProjectStatus>> {
        let mut projects = Vec::new();

        // Iterate over all entries in the database
        for result in self.db.iter() {
            // Each result is Result<(IVec, IVec), Error>
            let (_, value) = result?;

            // Try to deserialize, skip if it fails (corrupted entry)
            if let Ok(status) = serde_json::from_slice::<ProjectStatus>(&value) {
                projects.push(status);
            }
        }

        Ok(projects)
    }

    /// Unregister (delete) a project.
    pub fn unregister_project(&self, id: &str) -> DbResult<Option<ProjectStatus>> {
        // Remove returns the old value if it existed
        match self.db.remove(id.as_bytes())? {
            Some(bytes) => {
                self.db.flush()?;
                let status: ProjectStatus = serde_json::from_slice(&bytes)?;
                tracing::info!("Unregistered project: {}", id);
                Ok(Some(status))
            }
            None => Ok(None),
        }
    }

    /// Check if a project exists.
    pub fn project_exists(&self, id: &str) -> DbResult<bool> {
        Ok(self.db.contains_key(id.as_bytes())?)
    }
}

// ============================================
// TESTS
// ============================================

#[cfg(test)] // This module only compiles when running tests
mod tests {
    use super::*;

    // Helper to create a test database
    fn test_registry() -> Registry {
        Registry::open_temporary().expect("Failed to create test db")
    }

    #[test]
    fn test_register_and_get_project() {
        let registry = test_registry();

        // Register a project
        let info = registry
            .register_project("test-1", "Test Project", "/path/to/project")
            .expect("Failed to register");

        assert_eq!(info.id, "test-1");
        assert_eq!(info.name, "Test Project");

        // Retrieve it
        let status = registry
            .get_project("test-1")
            .expect("Failed to get")
            .expect("Project not found");

        assert_eq!(status.project.name, "Test Project");
    }

    #[test]
    fn test_list_projects() {
        let registry = test_registry();

        // Register multiple projects
        registry
            .register_project("p1", "Project 1", "/path/1")
            .unwrap();
        registry
            .register_project("p2", "Project 2", "/path/2")
            .unwrap();

        let projects = registry.list_projects().expect("Failed to list");
        assert_eq!(projects.len(), 2);
    }

    #[test]
    fn test_unregister_project() {
        let registry = test_registry();

        registry
            .register_project("to-delete", "Delete Me", "/path")
            .unwrap();

        assert!(registry.project_exists("to-delete").unwrap());

        registry.unregister_project("to-delete").unwrap();

        assert!(!registry.project_exists("to-delete").unwrap());
    }
}
