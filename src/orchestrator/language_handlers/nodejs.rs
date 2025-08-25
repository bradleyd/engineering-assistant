use async_trait::async_trait;

use crate::types::{
    analysis::{Issue, Priority, Recommendation, RecommendationCategory},
    project::ProjectType,
    tool::ToolResult,
};

use super::traits::{LanguageHandler, SystemToolData};

pub struct NodeJSHandler;

impl NodeJSHandler {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl LanguageHandler for NodeJSHandler {
    fn project_type(&self) -> ProjectType {
        ProjectType::NodeJs
    }

    async fn get_required_tools(&self) -> Vec<String> {
        vec![
            "fs_scan".to_string(),
            "sys_info".to_string(),
            // TODO: Add package.json parser when available
        ]
    }

    fn generate_recommendations(&self, system_data: &SystemToolData) -> Vec<Recommendation> {
        let mut recommendations = vec![];

        if !system_data.is_runtime_available("node") {
            recommendations.push(Recommendation {
                description: "Install Node.js from https://nodejs.org/".to_string(),
                command: None,
                priority: Priority::Critical,
                category: RecommendationCategory::Setup,
            });
            return recommendations;
        }

        // Recommend package manager
        if system_data.is_runtime_available("npm") {
            recommendations.push(Recommendation {
                description: "Install dependencies with 'npm install'".to_string(),
                command: Some("npm install".to_string()),
                priority: Priority::High,
                category: RecommendationCategory::Dependencies,
            });

            recommendations.push(Recommendation {
                description: "Run tests with 'npm test'".to_string(),
                command: Some("npm test".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });

            recommendations.push(Recommendation {
                description: "Start development server with 'npm start' or 'npm run dev'".to_string(),
                command: Some("npm start".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        }

        if system_data.is_runtime_available("yarn") {
            recommendations.push(Recommendation {
                description: "Yarn is available as an alternative package manager".to_string(),
                command: Some("yarn install".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Dependencies,
            });
        }

        if system_data.is_runtime_available("pnpm") {
            recommendations.push(Recommendation {
                description: "PNPM is available for faster, more efficient package management".to_string(),
                command: Some("pnpm install".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Dependencies,
            });
        }

        recommendations
    }

    fn detect_issues(&self, _tool_results: &[ToolResult]) -> Vec<Issue> {
        let mut issues = vec![];

        // TODO: Implement Node.js-specific issue detection
        // Examples:
        // - package-lock.json out of sync with package.json
        // - Missing dependencies in package.json
        // - Outdated Node.js version
        // - Security vulnerabilities in dependencies

        issues
    }

    fn get_general_recommendations(&self) -> Vec<Recommendation> {
        vec![
            Recommendation {
                description: "Consider using a Node.js version manager like nvm".to_string(),
                command: None,
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
            Recommendation {
                description: "Use 'npm audit' to check for security vulnerabilities".to_string(),
                command: Some("npm audit".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Security,
            },
        ]
    }
}