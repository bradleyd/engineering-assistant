use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod cli;
mod orchestrator;
mod tools;
mod types;
mod utils;

use crate::{
    cli::{Cli, Commands},
    orchestrator::Orchestrator,
    utils::Config,
};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    init_tracing();

    // Parse command line arguments
    let cli = Cli::parse();

    // Load configuration
    let config = Config::load(&cli.config)?;

    // Create orchestrator
    let orchestrator = Orchestrator::new(config.clone()).await?;

    // Execute command
    match cli.command {
        Commands::Analyze {
            path,
            analysis_type,
            format,
            output,
            verbose,
        } => {
            info!("Starting project analysis");

            let result = orchestrator
                .analyze_project(&path, analysis_type, verbose)
                .await?;

            // Output results
            match format {
                crate::cli::OutputFormat::Human => {
                    println!("{}", format_human_output(&result));
                }
                crate::cli::OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&result)?);
                }
                crate::cli::OutputFormat::Yaml => {
                    println!("{}", serde_yaml::to_string(&result)?);
                }
            }

            // Write to file if specified
            if let Some(output_path) = output {
                let content = match format {
                    crate::cli::OutputFormat::Human => format_human_output(&result),
                    crate::cli::OutputFormat::Json => serde_json::to_string_pretty(&result)?,
                    crate::cli::OutputFormat::Yaml => serde_yaml::to_string(&result)?,
                };
                std::fs::write(output_path, content)?;
            }
        }
        Commands::Config { action } => match action {
            crate::cli::ConfigAction::Show => {
                println!("{}", config.display());
            }
            crate::cli::ConfigAction::Set { key, value } => {
                config.set(&key, &value)?;
                println!("{} {} = {}", "Set".green(), key.blue(), value);
            }
        },
        Commands::Tools { action } => match action {
            crate::cli::ToolAction::List => {
                let tools = orchestrator.list_tools();
                println!("{}", "Available Tools:".blue().bold());
                for tool in tools {
                    println!("  {} - {}", tool.name.green(), tool.description);
                }
            }
            crate::cli::ToolAction::Test { tool_name } => {
                let result = orchestrator.test_tool(&tool_name).await?;
                if result {
                    println!(
                        "{} Tool '{}' is working correctly",
                        "✓".green(),
                        tool_name.blue()
                    );
                } else {
                    println!("{} Tool '{}' failed test", "✗".red(), tool_name.blue());
                }
            }
        },
    }

    Ok(())
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "engineering_assistant=info".into());

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn format_human_output(result: &crate::types::analysis::ProjectAnalysis) -> String {
    let mut output = String::new();

    output.push_str(&format!(
        "{}\n",
        "🔍 Project Analysis Results".blue().bold()
    ));
    output.push_str(&format!("Path: {}\n", result.path.display()));
    output.push_str(&format!(
        "Type: {}\n",
        result.project_type.to_string().green()
    ));
    output.push_str(&format!(
        "Confidence: {:.1}%\n",
        result.confidence * 100.0
    ));
    
    // Add timing information
    let duration_ms = result.analysis_metadata.duration_ms;
    let duration_str = if duration_ms < 1000 {
        format!("{}ms", duration_ms)
    } else if duration_ms < 60000 {
        format!("{:.1}s", duration_ms as f64 / 1000.0)
    } else {
        let seconds = duration_ms as f64 / 1000.0;
        let minutes = (seconds / 60.0) as u32;
        let remaining_seconds = seconds % 60.0;
        format!("{}m {:.1}s", minutes, remaining_seconds)
    };
    
    output.push_str(&format!(
        "Analysis Time: {}\n\n",
        duration_str.cyan()
    ));

    if !result.technologies.is_empty() {
        output.push_str(&format!("{}\n", "📚 Technologies Detected:".blue().bold()));
        for tech in &result.technologies {
            let version_info = tech
                .version
                .as_ref()
                .map_or(String::new(), |v| format!(" {}", v));
            output.push_str(&format!("  • {} {}\n", tech.name.green(), version_info));
        }
        output.push('\n');
    }

    if !result.dependencies.is_empty() {
        output.push_str(&format!("{}\n", "📦 Dependencies:".blue().bold()));
        for dep in &result.dependencies {
            let status = if dep.missing {
                "❌ Missing"
            } else {
                "✅ Found"
            };

            let version_info = dep
                .version
                .as_ref()
                .map_or(String::new(), |v| format!(" {}", v));
            output.push_str(&format!(
                "  {} {} {}\n",
                status,
                dep.name.green(),
                version_info
            ));
        }
        output.push('\n');
    }

    if !result.recommendations.is_empty() {
        output.push_str(&format!("{}\n", "💡 Recommendations:".yellow().bold()));
        for rec in &result.recommendations {
            output.push_str(&format!("  • {}\n", rec.description));
            if let Some(command) = &rec.command {
                output.push_str(&format!("    Run: {}\n", command.blue()));
            }
        }
        output.push('\n');
    }

    if !result.issues.is_empty() {
        output.push_str(&format!("{}\n", "⚠️  Issues Found:".red().bold()));
        for issue in &result.issues {
            output.push_str(&format!(
                "  • {} ({})\n",
                issue.description,
                issue.severity.to_string().red()
            ));
        }
    }

    output
}
