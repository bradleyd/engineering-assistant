use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;
use tracing::debug;

use crate::{
    types::tool::{ToolParams, ToolResult},
    utils::Config,
};

pub struct LLMClient {
    config: Arc<Config>,
    client: Client,
    base_url: String,
}

impl LLMClient {
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        let client = Client::new();

        let base_url = config
            .llm
            .base_url
            .as_ref()
            .unwrap_or(&"http://localhost:11434".to_string())
            .clone();

        let llm_client = Self {
            config,
            client,
            base_url,
        };

        // Test connection to local Llama
        llm_client.test_connection().await?;

        Ok(llm_client)
    }

    /// Test connection to local Llama server
    async fn test_connection(&self) -> Result<()> {
        let url = format!("{}/api/tags", self.base_url);

        match self.client.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    debug!(
                        "Successfully connected to Llama server at {}",
                        self.base_url
                    );
                    Ok(())
                } else {
                    anyhow::bail!("Llama server responded with status: {}", response.status());
                }
            }
            Err(e) => {
                anyhow::bail!(
                    "Failed to connect to Llama server at {}: {}. Make sure Ollama is running with 'ollama serve'",
                    self.base_url,
                    e
                );
            }
        }
    }

    /// Generate orchestration decisions
    pub async fn orchestrate_analysis(
        &self,
        project_context: &ProjectContext,
        available_tools: &[String],
        previous_results: &[ToolResult],
    ) -> Result<OrchestrationDecision> {
        let prompt =
            self.build_orchestration_prompt(project_context, available_tools, previous_results);

        let response = self.generate_completion(&prompt).await?;

        // Parse the structured response
        self.parse_orchestration_response(&response)
    }

    /// Analyze project type from initial scan
    pub async fn analyze_project_type(
        &self,
        scan_result: &ToolResult,
    ) -> Result<ProjectTypeAnalysis> {
        let prompt = self.build_project_type_prompt(scan_result);

        let response = self.generate_completion(&prompt).await?;

        self.parse_project_type_response(&response)
    }

    /// Core completion generation
    async fn generate_completion(&self, prompt: &str) -> Result<String> {
        let url = format!("{}/api/generate", self.base_url);

        let request_body = json!({
            "model": self.config.llm.model,
            "prompt": prompt,
            "stream": false,
            "options": {
                "temperature": self.config.llm.temperature,
                "num_predict": self.config.llm.max_tokens,
                "top_k": 40,
                "top_p": 0.9,
            }
        });

        debug!(
            "Sending request to Llama: {}",
            serde_json::to_string_pretty(&request_body)?
        );

        let response = self
            .client
            .post(&url)
            .json(&request_body)
            .send()
            .await
            .context("Failed to send request to Llama server")?;

        let status = response.status();
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Llama server error {}: {}", status, error_text);
        }

        let response_json: LlamaResponse = response
            .json()
            .await
            .context("Failed to parse Llama response")?;

        Ok(response_json.response)
    }

    /// Build orchestration prompt
    fn build_orchestration_prompt(
        &self,
        context: &ProjectContext,
        tools: &[String],
        previous_results: &[ToolResult],
    ) -> String {
        let mut prompt = String::new();

        prompt.push_str("You are an engineering assistant analyzing a software project. ");
        prompt.push_str(
            "Your job is to decide what tool to run next based on the current context.\n\n",
        );

        prompt.push_str("# PROJECT CONTEXT\n");
        prompt.push_str(&format!("Path: {}\n", context.path.display()));
        prompt.push_str(&format!("Goal: {}\n", context.analysis_goal));

        if !previous_results.is_empty() {
            prompt.push_str("\n# PREVIOUS TOOL RESULTS\n");
            for result in previous_results {
                prompt.push_str(&format!("Tool: {}\n", result.metadata.tool_name));
                prompt.push_str(&format!("Success: {}\n", result.success));
                if let Some(error) = &result.error {
                    prompt.push_str(&format!("Error: {}\n", error));
                } else {
                    prompt.push_str(&format!(
                        "Data: {}\n",
                        serde_json::to_string_pretty(&result.data).unwrap_or_default()
                    ));
                }
                prompt.push_str("\n");
            }
        }

        prompt.push_str("\n# AVAILABLE TOOLS\n");
        for tool in tools {
            prompt.push_str(&format!("- {}\n", tool));
        }

        prompt.push_str("\n# INSTRUCTIONS\n");
        prompt.push_str("You must respond with ONLY a valid JSON object in ONE of these formats:\n\n");
        prompt.push_str("Single tool execution:\n");
        prompt.push_str("{\n");
        prompt.push_str("  \"action\": \"run_tool\",\n");
        prompt.push_str("  \"tool_name\": \"sys_info\",\n");
        prompt.push_str("  \"parameters\": {\"mode\": \"development\"},\n");
        prompt.push_str("  \"reasoning\": \"Need to gather system information\"\n");
        prompt.push_str("}\n\n");
        prompt.push_str("Parallel tool execution (for independent tools):\n");
        prompt.push_str("{\n");
        prompt.push_str("  \"action\": \"run_tools_batch\",\n");
        prompt.push_str("  \"tools\": [\n");
        prompt.push_str("    {\"name\": \"sys_info\", \"parameters\": {\"mode\": \"development\"}},\n");
        prompt.push_str("    {\"name\": \"file_read\", \"parameters\": {\"path\": \"README.md\"}}\n");
        prompt.push_str("  ],\n");
        prompt.push_str("  \"reasoning\": \"These tools are independent and can run in parallel\"\n");
        prompt.push_str("}\n\n");
        prompt.push_str("Valid actions: run_tool, run_tools_batch, analyze, complete\n");
        prompt.push_str("- run_tool: Execute a single tool\n");
        prompt.push_str("- run_tools_batch: Execute multiple independent tools in parallel\n");
        prompt.push_str("- analyze: Analyze current data without running tools\n");
        prompt.push_str("- complete: Finish analysis if sufficient data gathered\n\n");
        prompt.push_str("Use run_tools_batch when tools are independent and can run simultaneously.\n");
        prompt.push_str("Use run_tool when the next tool depends on previous results.\n");
        prompt.push_str("Available tools: fs_scan, file_read, sys_info\n");
        prompt.push_str("Do not include any other text, only the JSON object.\n");

        prompt
    }

    fn build_project_type_prompt(&self, scan_result: &ToolResult) -> String {
        format!(
            "Analyze the directory scan below and determine the project type.\n\n\
            SCAN RESULTS:\n{}\n\n\
            You must respond with ONLY a valid JSON object in this exact format:\n\
            {{\n\
              \"project_type\": \"rust\",\n\
              \"confidence\": 0.95,\n\
              \"evidence\": [\"Cargo.toml\", \"src/main.rs\"],\n\
              \"reasoning\": \"Found Cargo.toml and Rust source files\"\n\
            }}\n\n\
            Project type detection rules:\n\
            - rust: Cargo.toml file present AND .rs files in src/ directory\n\
            - nodejs: package.json file present\n\
            - python: requirements.txt, pyproject.toml, or .py files\n\
            - go: go.mod file present OR .go files\n\
            - java: pom.xml, build.gradle, or .java files\n\
            - csharp: .csproj, .sln files or .cs files\n\
            - cpp: CMakeLists.txt, Makefile, or .cpp/.h files\n\
            - mixed: multiple project types detected\n\
            - unknown: cannot determine project type\n\n\
            Valid project types: nodejs, python, rust, go, java, csharp, cpp, ruby, php, mixed, unknown\n\
            Confidence must be between 0.0 and 1.0\n\
            Evidence should be a list of relevant filenames that led to your decision\n\
            Do not include any other text, only the JSON object.",
            serde_json::to_string_pretty(&scan_result.data).unwrap_or_default()
        )
    }

    fn parse_orchestration_response(&self, response: &str) -> Result<OrchestrationDecision> {
        // Look for JSON block in markdown format first
        if let Some(json_start_pos) = response.find("```json") {
            let search_start = json_start_pos + 7; // Skip past "```json"
            if search_start < response.len() {
                if let Some(json_end_offset) = response[search_start..].find("```") {
                    let json_end_pos = search_start + json_end_offset;
                    let json_content = &response[search_start..json_end_pos];
                    if let Ok(parsed) = serde_json::from_str::<OrchestrationDecision>(json_content.trim()) {
                        return Ok(parsed);
                    }
                }
            }
        }

        // Look for markdown-style JSON block
        if let Some(json_start_pos) = response.find("```\n{") {
            let search_start = json_start_pos + 4; // Skip past "```\n"
            if search_start < response.len() {
                if let Some(json_end_offset) = response[search_start..].find("\n```") {
                    let json_end_pos = search_start + json_end_offset;
                    let json_content = &response[search_start..json_end_pos];
                    if let Ok(parsed) = serde_json::from_str::<OrchestrationDecision>(json_content.trim()) {
                        return Ok(parsed);
                    }
                }
            }
        }

        // Fallback to looking for any JSON block
        if let Some(json_start) = response.find('{') {
            if let Some(json_end) = response.rfind('}') {
                if json_start <= json_end {
                    let json_str = &response[json_start..=json_end];
                    if let Ok(parsed) = serde_json::from_str::<OrchestrationDecision>(json_str) {
                        return Ok(parsed);
                    }
                }
            }
        }

        // Last resort: create a fallback decision to complete analysis
        Ok(OrchestrationDecision {
            action: OrchestrationAction::Complete,
            tool_name: None,
            parameters: None,
            reasoning: format!("Failed to parse LLM response, completing analysis. Original response: {}", response.chars().take(200).collect::<String>()),
            tools: None,
        })
    }

    fn parse_project_type_response(&self, response: &str) -> Result<ProjectTypeAnalysis> {
        // Look for JSON block in markdown format first
        if let Some(json_start_pos) = response.find("```json") {
            let search_start = json_start_pos + 7; // Skip past "```json"
            if search_start < response.len() {
                if let Some(json_end_offset) = response[search_start..].find("```") {
                    let json_end_pos = search_start + json_end_offset;
                    let json_content = &response[search_start..json_end_pos];
                    if let Ok(parsed) = serde_json::from_str::<ProjectTypeAnalysis>(json_content.trim()) {
                        return Ok(parsed);
                    }
                }
            }
        }

        // Look for markdown-style JSON block
        if let Some(json_start_pos) = response.find("```\n{") {
            let search_start = json_start_pos + 4; // Skip past "```\n"
            if search_start < response.len() {
                if let Some(json_end_offset) = response[search_start..].find("\n```") {
                    let json_end_pos = search_start + json_end_offset;
                    let json_content = &response[search_start..json_end_pos];
                    if let Ok(parsed) = serde_json::from_str::<ProjectTypeAnalysis>(json_content.trim()) {
                        return Ok(parsed);
                    }
                }
            }
        }

        // Fallback to looking for any JSON block
        if let Some(json_start) = response.find('{') {
            if let Some(json_end) = response.rfind('}') {
                if json_start <= json_end {
                    let json_str = &response[json_start..=json_end];
                    if let Ok(parsed) = serde_json::from_str::<ProjectTypeAnalysis>(json_str) {
                        return Ok(parsed);
                    }
                }
            }
        }

        // Last resort: create a fallback response based on simple heuristics
        let fallback_type = if response.contains("Cargo.toml") || (response.to_lowercase().contains("rust") && response.contains(".rs")) {
            "rust"
        } else if response.contains("package.json") || response.to_lowercase().contains("nodejs") {
            "nodejs"
        } else if response.contains("requirements.txt") || response.contains("pyproject.toml") || (response.to_lowercase().contains("python") && response.contains(".py")) {
            "python"
        } else if response.contains("go.mod") || (response.to_lowercase().contains("go") && response.contains(".go")) {
            "go"
        } else if response.contains("pom.xml") || response.contains("build.gradle") {
            "java"
        } else {
            "unknown"
        };

        Ok(ProjectTypeAnalysis {
            project_type: fallback_type.to_string(),
            confidence: 0.5,
            evidence: vec![EvidenceItem::String("Fallback analysis".to_string())],
            reasoning: format!("Failed to parse LLM response, used fallback heuristics. Original response: {}", response.chars().take(200).collect::<String>()),
        })
    }
}

#[derive(Debug, Deserialize)]
struct LlamaResponse {
    response: String,
    done: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrchestrationDecision {
    pub action: OrchestrationAction,
    pub tool_name: Option<String>,
    pub parameters: Option<serde_json::Value>,
    pub reasoning: String,
    // New fields for parallel execution
    pub tools: Option<Vec<ToolRequest>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolRequest {
    pub name: String,
    pub parameters: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrchestrationAction {
    RunTool,
    RunToolsBatch,  // New action for parallel execution
    Analyze,
    Complete,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectTypeAnalysis {
    pub project_type: String,
    pub confidence: f64,
    pub evidence: Vec<EvidenceItem>,
    pub reasoning: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EvidenceItem {
    String(String),
    Object {
        extension: String,
        path: String,
        size: u64,
    },
}

#[derive(Debug)]
pub struct ProjectContext {
    pub path: std::path::PathBuf,
    pub analysis_goal: String,
}
