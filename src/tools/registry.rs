use std::collections::HashMap;
use std::sync::Arc;

use crate::types::tool::{Tool, ToolInfo};

use super::filesystem::{FileReader, FileScanner};
use super::system::SystemInfo;

/// Registry for managing and accessing tools
pub struct Registry {
    tools: HashMap<String, Arc<dyn Tool>>,
}

impl Registry {
    /// Create a new tool registry with default tools
    pub fn new() -> Self {
        let mut registry = Self {
            tools: HashMap::new(),
        };

        // Register default tools
        registry.register_default_tools();

        registry
    }

    /// Register a tool in the registry
    pub fn register<T: Tool + 'static>(&mut self, tool: T) {
        let info = tool.info();
        self.tools.insert(info.name.clone(), Arc::new(tool));
    }

    /// Get a tool by name
    pub fn get_tool(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools.get(name).cloned()
    }

    /// List all available tools
    pub fn list_tools(&self) -> Vec<ToolInfo> {
        self.tools.values().map(|tool| tool.info()).collect()
    }

    /// Get count of registered tools
    pub fn count(&self) -> usize {
        self.tools.len()
    }

    /// Register all default tools
    fn register_default_tools(&mut self) {
        // File system tools
        self.register(FileScanner::new());
        self.register(FileReader::new());

        // System tools
        self.register(SystemInfo::new());
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}
