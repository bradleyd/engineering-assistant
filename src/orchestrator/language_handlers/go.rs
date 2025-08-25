use async_trait::async_trait;

use crate::types::{
    analysis::{Issue, Priority, Recommendation, RecommendationCategory},
    project::ProjectType,
    tool::ToolResult,
};

use super::traits::{LanguageHandler, SystemToolData};

pub struct GoHandler;

impl GoHandler {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl LanguageHandler for GoHandler {
    fn project_type(&self) -> ProjectType {
        ProjectType::Go
    }

    async fn get_required_tools(&self) -> Vec<String> {
        vec![
            "fs_scan".to_string(),
            "sys_info".to_string(),
            // TODO: Add go.mod parser when available
        ]
    }

    fn generate_recommendations(&self, system_data: &SystemToolData) -> Vec<Recommendation> {
        let mut recommendations = vec![];

        if !system_data.is_runtime_available("go") {
            recommendations.push(Recommendation {
                description: "Install Go from https://golang.org/".to_string(),
                command: None,
                priority: Priority::Critical,
                category: RecommendationCategory::Setup,
            });
            return recommendations;
        }

        recommendations.push(Recommendation {
            description: "Download dependencies with 'go mod download'".to_string(),
            command: Some("go mod download".to_string()),
            priority: Priority::High,
            category: RecommendationCategory::Dependencies,
        });

        recommendations.push(Recommendation {
            description: "Build the project with 'go build'".to_string(),
            command: Some("go build".to_string()),
            priority: Priority::High,
            category: RecommendationCategory::Dependencies,
        });

        recommendations.push(Recommendation {
            description: "Run tests with 'go test'".to_string(),
            command: Some("go test ./...".to_string()),
            priority: Priority::Medium,
            category: RecommendationCategory::Setup,
        });

        recommendations.push(Recommendation {
            description: "Format code with 'go fmt'".to_string(),
            command: Some("go fmt ./...".to_string()),
            priority: Priority::Low,
            category: RecommendationCategory::Setup,
        });

        recommendations
    }

    fn detect_issues(&self, _tool_results: &[ToolResult]) -> Vec<Issue> {
        let mut issues = vec![];

        // TODO: Implement Go-specific issue detection
        // Examples:
        // - Missing go.mod file
        // - Outdated Go version
        // - Security vulnerabilities in dependencies
        // - go.sum out of sync

        issues
    }

    fn get_general_recommendations(&self) -> Vec<Recommendation> {
        vec![
            Recommendation {
                description: "Use 'go vet' for additional code analysis".to_string(),
                command: Some("go vet ./...".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
            Recommendation {
                description: "Consider using golangci-lint for comprehensive linting".to_string(),
                command: Some("golangci-lint run".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
        ]
    }
}