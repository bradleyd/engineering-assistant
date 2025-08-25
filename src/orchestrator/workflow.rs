use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{debug, info};

use crate::{
    cli::AnalysisType,
    tools::Registry,
    types::{
        analysis::{
            AnalysisMetadata, Issue, IssueCategory, Priority, ProjectAnalysis, Recommendation,
            RecommendationCategory, Severity,
        },
        project::{Dependency, ProjectType, Technology},
        tool::{ToolContext, ToolParams, ToolResult},
    },
    utils::Config,
};

use super::{
    context::AnalysisContext,
    context::ContextManager,
    language_handlers::{create_handler, SystemToolData},
    llm::{LLMClient, OrchestrationAction, ProjectContext, ToolRequest},
};

pub struct WorkflowEngine {
    config: Arc<Config>,
    llm_client: Arc<LLMClient>,
    tool_registry: Arc<Registry>,
    context_manager: Arc<ContextManager>,
}

impl WorkflowEngine {
    pub fn new(
        config: Arc<Config>,
        llm_client: Arc<LLMClient>,
        tool_registry: Arc<Registry>,
        context_manager: Arc<ContextManager>,
    ) -> Self {
        Self {
            config,
            llm_client,
            tool_registry,
            context_manager,
        }
    }

    pub async fn execute_analysis(
        &self,
        context: AnalysisContext,
        analysis_type: AnalysisType,
        verbose: bool,
    ) -> Result<ProjectAnalysis> {
        let start_time = std::time::Instant::now();
        let mut tools_used = Vec::new();
        let mut tool_results = Vec::new();

        info!(
            "Starting analysis workflow for: {}",
            context.project_path.display()
        );

        // Create project context for LLM
        let project_context = ProjectContext {
            path: context.project_path.clone(),
            analysis_goal: format!("{:?} analysis", analysis_type),
        };

        // Step 1: Initial file system scan
        let scan_result = self.run_initial_scan(&context).await?;
        tools_used.push("fs_scan".to_string());
        tool_results.push(scan_result.clone());

        if verbose {
            println!("📁 Completed initial directory scan");
        }

        // Step 2: LLM-guided project type analysis
        let project_type_analysis = self.llm_client.analyze_project_type(&scan_result).await?;

        if verbose {
            println!(
                "🔍 Detected project type: {} (confidence: {:.1}%)",
                project_type_analysis.project_type,
                project_type_analysis.confidence * 100.0
            );
        }

        // Step 3: Orchestrated tool execution  
        let mut max_iterations = 4; // Increased for better analysis quality
        while max_iterations > 0 {
            let available_tools = self
                .tool_registry
                .list_tools()
                .iter()
                .map(|t| t.name.clone())
                .collect::<Vec<_>>();

            let decision = self
                .llm_client
                .orchestrate_analysis(&project_context, &available_tools, &tool_results)
                .await?;

            if verbose {
                println!(
                    "🤖 LLM Decision: {:?} - {}",
                    decision.action, decision.reasoning
                );
            }

            match decision.action {
                OrchestrationAction::RunTool => {
                    if let Some(tool_name) = decision.tool_name {
                        let result = self
                            .execute_tool(&context, &tool_name, decision.parameters)
                            .await?;
                        tools_used.push(tool_name);
                        tool_results.push(result);
                    }
                }
                OrchestrationAction::RunToolsBatch => {
                    if let Some(tool_requests) = decision.tools {
                        let num_tools = tool_requests.len();
                        let results = self
                            .execute_tools_parallel(&context, tool_requests)
                            .await?;
                        
                        for result in results {
                            tools_used.push(result.metadata.tool_name.clone());
                            tool_results.push(result);
                        }
                        
                        if verbose {
                            println!("⚡ Executed {} tools in parallel", num_tools);
                        }
                    }
                }
                OrchestrationAction::Analyze => {
                    // LLM wants to analyze current data
                    debug!("LLM analyzing current results...");
                }
                OrchestrationAction::Complete => {
                    info!("LLM decided analysis is complete");
                    break;
                }
            }

            max_iterations -= 1;
        }

        // Step 4: Generate final analysis
        let project_type = self.parse_project_type(&project_type_analysis.project_type);
        let technologies = self.extract_technologies(&tool_results);
        let dependencies = self.extract_dependencies(&tool_results);

        // Step 5: Generate recommendations
        let recommendations = self
            .generate_recommendations(&project_type, &tool_results)
            .await?;
        let issues = self.detect_issues(&project_type, &tool_results);

        let duration = start_time.elapsed().as_millis() as u64;

        Ok(ProjectAnalysis {
            path: context.project_path,
            project_type,
            confidence: project_type_analysis.confidence,
            technologies,
            dependencies,
            recommendations,
            issues,
            analysis_metadata: AnalysisMetadata {
                timestamp: chrono::Utc::now(),
                duration_ms: duration,
                tools_used,
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
        })
    }

    async fn run_initial_scan(&self, context: &AnalysisContext) -> Result<ToolResult> {
        let tool = self
            .tool_registry
            .get_tool("fs_scan")
            .ok_or_else(|| anyhow::anyhow!("fs_scan tool not found"))?;

        let params = ToolParams {
            command: "scan".to_string(),
            parameters: HashMap::new(),
            context: ToolContext {
                working_directory: context.project_path.clone(),
                project_root: Some(context.project_path.clone()),
                environment: std::env::vars().collect(),
                previous_results: vec![],
            },
        };

        tool.execute(params).await.map_err(Into::into)
    }

    async fn execute_tool(
        &self,
        context: &AnalysisContext,
        tool_name: &str,
        parameters: Option<serde_json::Value>,
    ) -> Result<ToolResult> {
        let tool = self
            .tool_registry
            .get_tool(tool_name)
            .ok_or_else(|| anyhow::anyhow!("Tool '{}' not found", tool_name))?;

        let mut params_map = HashMap::new();
        if let Some(params) = parameters {
            if let Some(obj) = params.as_object() {
                for (k, v) in obj {
                    params_map.insert(k.clone(), v.clone());
                }
            }
        }

        let params = ToolParams {
            command: tool_name.to_string(),
            parameters: params_map,
            context: ToolContext {
                working_directory: context.project_path.clone(),
                project_root: Some(context.project_path.clone()),
                environment: std::env::vars().collect(),
                previous_results: vec![],
            },
        };

        tool.execute(params).await.map_err(Into::into)
    }

    async fn execute_tools_parallel(
        &self,
        context: &AnalysisContext,
        tool_requests: Vec<ToolRequest>,
    ) -> Result<Vec<ToolResult>> {
        use tokio::task::JoinSet;
        
        let mut join_set = JoinSet::new();
        
        // Spawn concurrent tasks for each tool
        for tool_request in tool_requests {
            let tool_name = tool_request.name.clone();
            let tool = self
                .tool_registry
                .get_tool(&tool_name)
                .ok_or_else(|| anyhow::anyhow!("Tool '{}' not found", tool_name))?;
            
            let mut params_map = HashMap::new();
            if let Some(params) = tool_request.parameters {
                if let Some(obj) = params.as_object() {
                    for (k, v) in obj {
                        params_map.insert(k.clone(), v.clone());
                    }
                }
            }
            
            let params = ToolParams {
                command: tool_name.clone(),
                parameters: params_map,
                context: ToolContext {
                    working_directory: context.project_path.clone(),
                    project_root: Some(context.project_path.clone()),
                    environment: std::env::vars().collect(),
                    previous_results: vec![],
                },
            };
            
            // Clone the tool Arc for the async task
            let tool_clone = tool.clone();
            join_set.spawn(async move {
                let result = tool_clone.execute(params).await;
                (tool_name, result)
            });
        }
        
        // Collect results as they complete
        let mut results = Vec::new();
        while let Some(task_result) = join_set.join_next().await {
            match task_result {
                Ok((tool_name, tool_result)) => {
                    match tool_result {
                        Ok(result) => results.push(result),
                        Err(e) => {
                            tracing::warn!("Tool '{}' failed: {}", tool_name, e);
                            // Continue with other tools even if one fails
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Task join error: {}", e);
                }
            }
        }
        
        Ok(results)
    }

    fn parse_project_type(&self, type_str: &str) -> ProjectType {
        match type_str.to_lowercase().as_str() {
            "nodejs" | "node" => ProjectType::NodeJs,
            "python" => ProjectType::Python,
            "rust" => ProjectType::Rust,
            "go" => ProjectType::Go,
            "java" => ProjectType::Java,
            "csharp" | "c#" => ProjectType::CSharp,
            "cpp" | "c++" => ProjectType::Cpp,
            "ruby" => ProjectType::Ruby,
            "php" => ProjectType::Php,
            "mixed" => ProjectType::Mixed,
            _ => ProjectType::Unknown,
        }
    }

    fn extract_technologies(&self, _results: &[ToolResult]) -> Vec<Technology> {
        // TODO: Parse tool results to extract technology information
        vec![]
    }

    fn extract_dependencies(&self, _results: &[ToolResult]) -> Vec<Dependency> {
        // TODO: Parse tool results to extract dependency information
        vec![]
    }

    async fn generate_recommendations(
        &self,
        project_type: &ProjectType,
        results: &[ToolResult],
    ) -> Result<Vec<Recommendation>> {
        let mut recommendations = vec![];

        // Extract system tool data for intelligent recommendations
        let system_data = SystemToolData::from_tool_results(results);

        // Use language-specific handler if available
        if let Some(handler) = create_handler(project_type) {
            recommendations.extend(handler.generate_recommendations(&system_data));
            recommendations.extend(handler.get_general_recommendations());
        } else {
            recommendations.push(Recommendation {
                description: "Project type not fully detected. Manual inspection recommended"
                    .to_string(),
                command: None,
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        }


        Ok(recommendations)
    }



    fn detect_issues(&self, project_type: &ProjectType, results: &[ToolResult]) -> Vec<Issue> {
        let mut issues = vec![];

        // Use language-specific handler for issue detection if available
        if let Some(handler) = create_handler(project_type) {
            issues.extend(handler.detect_issues(results));
        }

        issues
    }
}


