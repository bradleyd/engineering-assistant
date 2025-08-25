use async_trait::async_trait;
use std::collections::HashMap;

use crate::types::{
    analysis::{Issue, Recommendation},
    project::ProjectType,
    tool::ToolResult,
};

/// Data structure to hold parsed system tool information
#[derive(Debug, Default)]
pub struct SystemToolData {
    pub runtimes: HashMap<String, RuntimeStatus>,
    pub environment: HashMap<String, String>,
}

#[derive(Debug)]
pub struct RuntimeStatus {
    pub available: bool,
    pub version: Option<String>,
    pub path: Option<String>,
}

impl SystemToolData {
    /// Check if a runtime is available
    pub fn is_runtime_available(&self, name: &str) -> bool {
        self.runtimes
            .get(name)
            .map(|status| status.available)
            .unwrap_or(false)
    }

    /// Get runtime version if available
    pub fn get_runtime_version(&self, name: &str) -> Option<&String> {
        self.runtimes
            .get(name)
            .and_then(|status| status.version.as_ref())
    }

    /// Extract system tool data from tool results
    pub fn from_tool_results(results: &[ToolResult]) -> Self {
        let mut system_data = SystemToolData::default();

        for result in results {
            if result.metadata.tool_name == "sys_info" && result.success {
                if let Some(runtimes) = result.data.get("runtimes") {
                    if let Some(runtimes_obj) = runtimes.as_object() {
                        for (name, info) in runtimes_obj {
                            if let Some(available) = info.get("available").and_then(|v| v.as_bool()) {
                                let version = info.get("version")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());
                                let path = info.get("path")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());
                                
                                system_data.runtimes.insert(name.clone(), RuntimeStatus {
                                    available,
                                    version,
                                    path,
                                });
                            }
                        }
                    }
                }

                // Extract environment data if needed
                if let Some(env) = result.data.get("environment") {
                    if let Some(env_obj) = env.as_object() {
                        for (key, value) in env_obj {
                            if let Some(val_str) = value.as_str() {
                                system_data.environment.insert(key.clone(), val_str.to_string());
                            }
                        }
                    }
                }
            }
        }

        system_data
    }
}

/// Trait for language-specific analysis and recommendations
#[async_trait]
pub trait LanguageHandler: Send + Sync {
    /// Get the project type this handler supports
    fn project_type(&self) -> ProjectType;

    /// Get list of tools that should be run for this language
    async fn get_required_tools(&self) -> Vec<String>;

    /// Generate language-specific recommendations based on system data
    fn generate_recommendations(&self, system_data: &SystemToolData) -> Vec<Recommendation>;

    /// Detect language-specific issues from tool results
    fn detect_issues(&self, tool_results: &[ToolResult]) -> Vec<Issue>;

    /// Generate general recommendations that apply to all projects of this type
    fn get_general_recommendations(&self) -> Vec<Recommendation> {
        vec![]
    }
}