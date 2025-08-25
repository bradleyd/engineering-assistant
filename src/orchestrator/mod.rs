pub mod context;
pub mod llm;
pub mod workflow;
pub mod language_handlers;

use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, info};

use crate::{
    cli::AnalysisType,
    tools::Registry,
    types::{analysis::ProjectAnalysis, tool::ToolInfo},
    utils::Config,
};

use self::{context::ContextManager, llm::LLMClient, workflow::WorkflowEngine};

/// Main orchestrator that coordinates analysis workflow
pub struct Orchestrator {
    config: Arc<Config>,
    llm_client: Arc<LLMClient>,
    tool_registry: Arc<Registry>,
    context_manager: Arc<ContextManager>,
    workflow_engine: Arc<WorkflowEngine>,
}

impl Orchestrator {
    /// Create a new orchestrator instance
    pub async fn new(config: Config) -> Result<Self> {
        let config = Arc::new(config);

        // Initialize LLM client
        let llm_client = Arc::new(LLMClient::new(config.clone()).await?);

        // Initialize tool registry
        let tool_registry = Arc::new(Registry::new());

        // Initialize context manager
        let context_manager = Arc::new(ContextManager::new(config.clone()));

        // Initialize workflow engine
        let workflow_engine = Arc::new(WorkflowEngine::new(
            config.clone(),
            llm_client.clone(),
            tool_registry.clone(),
            context_manager.clone(),
        ));

        Ok(Self {
            config,
            llm_client,
            tool_registry,
            context_manager,
            workflow_engine,
        })
    }

    /// Analyze a project directory
    pub async fn analyze_project(
        &self,
        path: &Path,
        analysis_type: Option<AnalysisType>,
        verbose: bool,
    ) -> Result<ProjectAnalysis> {
        let analysis_type = analysis_type.unwrap_or_default();

        info!(
            "Starting {} analysis of project at: {}",
            format!("{:?}", analysis_type).to_lowercase(),
            path.display()
        );

        // Initialize context for this analysis
        let context = self.context_manager.create_context(path).await?;

        // Execute analysis workflow
        let analysis = self
            .workflow_engine
            .execute_analysis(context, analysis_type, verbose)
            .await?;

        info!(
            "Analysis complete. Project type: {:?}, Confidence: {:.1}%",
            analysis.project_type,
            analysis.confidence * 100.0
        );

        Ok(analysis)
    }

    /// List available tools
    pub fn list_tools(&self) -> Vec<ToolInfo> {
        self.tool_registry.list_tools()
    }

    /// Test a specific tool
    pub async fn test_tool(&self, tool_name: &str) -> Result<bool> {
        debug!("Testing tool: {}", tool_name);

        match self.tool_registry.get_tool(tool_name) {
            Some(tool) => match tool.test().await {
                Ok(result) => Ok(result),
                Err(e) => {
                    debug!("Tool test failed: {}", e);
                    Ok(false)
                }
            },
            None => {
                debug!("Tool not found: {}", tool_name);
                Ok(false)
            }
        }
    }

    /// Get orchestrator statistics
    pub fn get_stats(&self) -> OrchestratorStats {
        OrchestratorStats {
            total_tools: self.tool_registry.count(),
            llm_provider: self.config.llm.provider.clone(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

/// Orchestrator statistics
#[derive(Debug)]
pub struct OrchestratorStats {
    pub total_tools: usize,
    pub llm_provider: String,
    pub version: String,
}
