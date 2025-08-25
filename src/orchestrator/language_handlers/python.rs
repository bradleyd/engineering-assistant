use async_trait::async_trait;

use crate::types::{
    analysis::{Issue, Priority, Recommendation, RecommendationCategory},
    project::ProjectType,
    tool::ToolResult,
};

use super::traits::{LanguageHandler, SystemToolData};

pub struct PythonHandler;

impl PythonHandler {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl LanguageHandler for PythonHandler {
    fn project_type(&self) -> ProjectType {
        ProjectType::Python
    }

    async fn get_required_tools(&self) -> Vec<String> {
        vec![
            "fs_scan".to_string(),
            "sys_info".to_string(),
            // TODO: Add requirements.txt / pyproject.toml parser when available
        ]
    }

    fn generate_recommendations(&self, system_data: &SystemToolData) -> Vec<Recommendation> {
        let mut recommendations = vec![];

        if !system_data.is_runtime_available("python") {
            recommendations.push(Recommendation {
                description: "Install Python from https://python.org/".to_string(),
                command: None,
                priority: Priority::Critical,
                category: RecommendationCategory::Setup,
            });
            return recommendations;
        }

        // Virtual environment recommendations
        recommendations.push(Recommendation {
            description: "Create a virtual environment for isolated dependencies".to_string(),
            command: Some("python -m venv .venv && source .venv/bin/activate".to_string()),
            priority: Priority::High,
            category: RecommendationCategory::Setup,
        });

        // Package manager recommendations
        if system_data.is_runtime_available("poetry") {
            recommendations.push(Recommendation {
                description: "Poetry is available for modern Python dependency management".to_string(),
                command: Some("poetry install".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Dependencies,
            });

            recommendations.push(Recommendation {
                description: "Run tests with 'poetry run pytest'".to_string(),
                command: Some("poetry run pytest".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        } else if system_data.is_runtime_available("pipenv") {
            recommendations.push(Recommendation {
                description: "Pipenv is available for dependency and virtual environment management".to_string(),
                command: Some("pipenv install".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Dependencies,
            });

            recommendations.push(Recommendation {
                description: "Run tests with 'pipenv run pytest'".to_string(),
                command: Some("pipenv run pytest".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        } else if system_data.is_runtime_available("pip") {
            recommendations.push(Recommendation {
                description: "Install dependencies with pip".to_string(),
                command: Some("pip install -r requirements.txt".to_string()),
                priority: Priority::High,
                category: RecommendationCategory::Dependencies,
            });

            recommendations.push(Recommendation {
                description: "Run tests with pytest (if available)".to_string(),
                command: Some("python -m pytest".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        }

        recommendations
    }

    fn detect_issues(&self, _tool_results: &[ToolResult]) -> Vec<Issue> {
        let mut issues = vec![];

        // TODO: Implement Python-specific issue detection
        // Examples:
        // - Missing requirements.txt or pyproject.toml
        // - Outdated Python version
        // - Security vulnerabilities in dependencies
        // - Missing virtual environment

        issues
    }

    fn get_general_recommendations(&self) -> Vec<Recommendation> {
        vec![
            Recommendation {
                description: "Consider using pyenv for Python version management".to_string(),
                command: None,
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
            Recommendation {
                description: "Use black for code formatting".to_string(),
                command: Some("pip install black && black .".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
            Recommendation {
                description: "Use flake8 for linting".to_string(),
                command: Some("pip install flake8 && flake8 .".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
        ]
    }
}