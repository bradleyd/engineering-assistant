use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// Tool execution parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParams {
    pub command: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub context: ToolContext,
}

/// Context passed to tools
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolContext {
    pub working_directory: std::path::PathBuf,
    pub project_root: Option<std::path::PathBuf>,
    pub environment: HashMap<String, String>,
    pub previous_results: Vec<ToolResult>,
}

/// Tool execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub data: serde_json::Value,
    pub error: Option<String>,
    pub metadata: ToolMetadata,
}

/// Tool metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolMetadata {
    pub tool_name: String,
    pub execution_time_ms: u64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub confidence: f64,
    pub cost_estimate: Option<f64>,
}

/// Tool information for registry
#[derive(Debug, Clone)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    pub category: ToolCategory,
    pub cost_estimate: Option<f64>,
}

/// Tool categories
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolCategory {
    FileSystem,
    System,
    PackageManager,
    Network,
    Analysis,
}

/// Tool trait that all tools must implement
#[async_trait]
pub trait Tool: Send + Sync {
    /// Execute the tool with given parameters
    async fn execute(&self, params: ToolParams) -> Result<ToolResult, ToolError>;

    /// Get tool information
    fn info(&self) -> ToolInfo;

    /// Validate parameters before execution
    fn validate_params(&self, params: &ToolParams) -> Result<(), ToolError> {
        // Default implementation - tools can override
        Ok(())
    }

    /// Test if tool is available and working
    async fn test(&self) -> Result<bool, ToolError> {
        // Default implementation - tools can override
        Ok(true)
    }
}

/// Tool execution errors
#[derive(Error, Debug)]
pub enum ToolError {
    #[error("Tool execution failed: {0}")]
    ExecutionFailed(String),

    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),

    #[error("Tool unavailable: {0}")]
    Unavailable(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Other error: {0}")]
    Other(String),
}

impl ToolResult {
    pub fn success(tool_name: &str, data: serde_json::Value) -> Self {
        Self {
            success: true,
            data,
            error: None,
            metadata: ToolMetadata {
                tool_name: tool_name.to_string(),
                execution_time_ms: 0,
                timestamp: chrono::Utc::now(),
                confidence: 1.0,
                cost_estimate: None,
            },
        }
    }

    pub fn error(tool_name: &str, error: &str) -> Self {
        Self {
            success: false,
            data: serde_json::Value::Null,
            error: Some(error.to_string()),
            metadata: ToolMetadata {
                tool_name: tool_name.to_string(),
                execution_time_ms: 0,
                timestamp: chrono::Utc::now(),
                confidence: 0.0,
                cost_estimate: None,
            },
        }
    }

    pub fn with_metadata(mut self, metadata: ToolMetadata) -> Self {
        self.metadata = metadata;
        self
    }
}
