use async_trait::async_trait;

use crate::types::{
    analysis::{Issue, IssueCategory, Priority, Recommendation, RecommendationCategory, Severity},
    project::ProjectType,
    tool::ToolResult,
};

use super::traits::{LanguageHandler, SystemToolData};

pub struct RustHandler;

impl RustHandler {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl LanguageHandler for RustHandler {
    fn project_type(&self) -> ProjectType {
        ProjectType::Rust
    }

    async fn get_required_tools(&self) -> Vec<String> {
        vec![
            "fs_scan".to_string(),
            "sys_info".to_string(),
            // TODO: Add cargo.toml parser when available
        ]
    }

    fn generate_recommendations(&self, system_data: &SystemToolData) -> Vec<Recommendation> {
        let mut recommendations = vec![];

        // Check core Rust toolchain
        let rust_available = system_data.is_runtime_available("rust");
        let cargo_available = system_data.is_runtime_available("cargo");

        if rust_available && cargo_available {
            recommendations.push(Recommendation {
                description: "Run 'cargo build' to compile the project".to_string(),
                command: Some("cargo build".to_string()),
                priority: Priority::High,
                category: RecommendationCategory::Dependencies,
            });

            recommendations.push(Recommendation {
                description: "Run 'cargo test' to execute tests".to_string(),
                command: Some("cargo test".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        } else {
            recommendations.push(Recommendation {
                description: "Install Rust toolchain from https://rustup.rs/".to_string(),
                command: Some("curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh".to_string()),
                priority: Priority::Critical,
                category: RecommendationCategory::Setup,
            });
            return recommendations; // Don't add other recommendations if core toolchain missing
        }

        // Check development tools
        if !system_data.is_runtime_available("rust-analyzer") {
            recommendations.push(Recommendation {
                description: "Install rust-analyzer for enhanced IDE support and code completion".to_string(),
                command: Some("rustup component add rust-analyzer".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        }

        if !system_data.is_runtime_available("rustfmt") {
            recommendations.push(Recommendation {
                description: "Install rustfmt for code formatting".to_string(),
                command: Some("rustup component add rustfmt".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        } else {
            recommendations.push(Recommendation {
                description: "Format code with 'cargo fmt'".to_string(),
                command: Some("cargo fmt".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            });
        }

        if !system_data.is_runtime_available("clippy") {
            recommendations.push(Recommendation {
                description: "Install Clippy for additional linting and best practices".to_string(),
                command: Some("rustup component add clippy".to_string()),
                priority: Priority::Medium,
                category: RecommendationCategory::Setup,
            });
        } else {
            recommendations.push(Recommendation {
                description: "Run Clippy for code quality analysis".to_string(),
                command: Some("cargo clippy".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            });
        }

        recommendations
    }

    fn detect_issues(&self, _tool_results: &[ToolResult]) -> Vec<Issue> {
        let mut issues = vec![];

        // TODO: Implement Rust-specific issue detection
        // Examples:
        // - Cargo.lock out of sync with Cargo.toml
        // - Missing dependencies in Cargo.toml
        // - Outdated Rust version
        // - Security vulnerabilities in dependencies

        issues
    }

    fn get_general_recommendations(&self) -> Vec<Recommendation> {
        vec![
            Recommendation {
                description: "Consider using 'cargo watch' for automatic rebuilds during development".to_string(),
                command: Some("cargo install cargo-watch".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Setup,
            },
            Recommendation {
                description: "Use 'cargo doc --open' to generate and view documentation".to_string(),
                command: Some("cargo doc --open".to_string()),
                priority: Priority::Low,
                category: RecommendationCategory::Documentation,
            },
        ]
    }
}