use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::{Dependency, ProjectType, Technology};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectAnalysis {
    pub path: PathBuf,
    pub project_type: ProjectType,
    pub confidence: f64,
    pub technologies: Vec<Technology>,
    pub dependencies: Vec<Dependency>,
    pub recommendations: Vec<Recommendation>,
    pub issues: Vec<Issue>,
    pub analysis_metadata: AnalysisMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub description: String,
    pub command: Option<String>,
    pub priority: Priority,
    pub category: RecommendationCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub description: String,
    pub severity: Severity,
    pub category: IssueCategory,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetadata {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub duration_ms: u64,
    pub tools_used: Vec<String>,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecommendationCategory {
    Setup,
    Dependencies,
    Configuration,
    Security,
    Performance,
    Documentation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IssueCategory {
    MissingDependency,
    ConfigurationError,
    SecurityVulnerability,
    PerformanceIssue,
    DocumentationIssue,
    Other,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Info => write!(f, "info"),
            Severity::Warning => write!(f, "warning"),
            Severity::Error => write!(f, "error"),
            Severity::Critical => write!(f, "critical"),
        }
    }
}
