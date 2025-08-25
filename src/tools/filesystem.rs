use async_trait::async_trait;
use serde_json::json;
use std::path::Path;
use walkdir::WalkDir;

use crate::types::tool::{
    Tool, ToolCategory, ToolError, ToolInfo, ToolMetadata, ToolParams, ToolResult,
};

/// File system scanner tool
pub struct FileScanner;

impl FileScanner {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for FileScanner {
    async fn execute(&self, params: ToolParams) -> Result<ToolResult, ToolError> {
        let start_time = std::time::Instant::now();

        let max_depth = params
            .parameters
            .get("max_depth")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as usize;

        let ignore_patterns = params
            .parameters
            .get("ignore_patterns")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_else(|| vec![".git".to_string(), "node_modules".to_string()]);

        let path = &params.context.working_directory;

        let mut files = Vec::new();
        let mut directories = Vec::new();
        let mut total_size = 0u64;

        for entry in WalkDir::new(path)
            .max_depth(max_depth)
            .into_iter()
            .filter_entry(|e| {
                !ignore_patterns.iter().any(|pattern| {
                    e.path()
                        .components()
                        .any(|component| component.as_os_str().to_string_lossy().contains(pattern))
                })
            })
        {
            match entry {
                Ok(entry) => {
                    let metadata = match entry.metadata() {
                        Ok(meta) => meta,
                        Err(_) => continue,
                    };

                    let relative_path = entry
                        .path()
                        .strip_prefix(path)
                        .unwrap_or(entry.path())
                        .to_string_lossy()
                        .to_string();

                    if metadata.is_file() {
                        total_size += metadata.len();
                        files.push(json!({
                            "path": relative_path,
                            "size": metadata.len(),
                            "extension": entry.path().extension()
                                .and_then(|ext| ext.to_str())
                                .unwrap_or(""),
                        }));
                    } else if metadata.is_dir() && entry.depth() > 0 {
                        directories.push(json!({
                            "path": relative_path,
                            "depth": entry.depth(),
                        }));
                    }
                }
                Err(_) => continue,
            }
        }

        let execution_time = start_time.elapsed().as_millis() as u64;

        let result_data = json!({
            "summary": {
                "total_files": files.len(),
                "total_directories": directories.len(),
                "total_size_bytes": total_size,
                "scanned_path": path.display().to_string(),
            },
            "files": files,
            "directories": directories,
        });

        let metadata = ToolMetadata {
            tool_name: self.info().name,
            execution_time_ms: execution_time,
            timestamp: chrono::Utc::now(),
            confidence: 1.0,
            cost_estimate: None,
        };

        Ok(ToolResult::success(&self.info().name, result_data).with_metadata(metadata))
    }

    fn info(&self) -> ToolInfo {
        ToolInfo {
            name: "fs_scan".to_string(),
            description: "Recursively scan directory structure and collect file information"
                .to_string(),
            category: ToolCategory::FileSystem,
            cost_estimate: None,
        }
    }
}

/// File reader tool
pub struct FileReader;

impl FileReader {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for FileReader {
    async fn execute(&self, params: ToolParams) -> Result<ToolResult, ToolError> {
        let start_time = std::time::Instant::now();

        let file_path = params
            .parameters
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::InvalidParameters("Missing 'path' parameter".to_string()))?;

        let max_size = params
            .parameters
            .get("max_size")
            .and_then(|v| v.as_u64())
            .unwrap_or(1024 * 1024); // 1MB default

        let full_path = params.context.working_directory.join(file_path);

        if !full_path.exists() {
            return Err(ToolError::ExecutionFailed(format!(
                "File not found: {}",
                file_path
            )));
        }

        let metadata = std::fs::metadata(&full_path).map_err(|e| ToolError::Io(e))?;

        if metadata.len() > max_size {
            return Err(ToolError::ExecutionFailed(format!(
                "File too large: {} bytes (max: {} bytes)",
                metadata.len(),
                max_size
            )));
        }

        let contents = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| ToolError::Io(e))?;

        let execution_time = start_time.elapsed().as_millis() as u64;

        let result_data = json!({
            "path": file_path,
            "size": metadata.len(),
            "contents": contents,
            "encoding": "utf-8",
        });

        let metadata = ToolMetadata {
            tool_name: self.info().name,
            execution_time_ms: execution_time,
            timestamp: chrono::Utc::now(),
            confidence: 1.0,
            cost_estimate: None,
        };

        Ok(ToolResult::success(&self.info().name, result_data).with_metadata(metadata))
    }

    fn info(&self) -> ToolInfo {
        ToolInfo {
            name: "file_read".to_string(),
            description: "Read contents of a text file".to_string(),
            category: ToolCategory::FileSystem,
            cost_estimate: None,
        }
    }

    fn validate_params(&self, params: &ToolParams) -> Result<(), ToolError> {
        if !params.parameters.contains_key("path") {
            return Err(ToolError::InvalidParameters(
                "Missing 'path' parameter".to_string(),
            ));
        }
        Ok(())
    }
}
