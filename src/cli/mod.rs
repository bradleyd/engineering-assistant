use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "ea")]
#[command(about = "Engineering Assistant - Analyze and set up development projects")]
#[command(version)]
pub struct Cli {
    /// Path to configuration file
    #[arg(short, long, env = "EA_CONFIG")]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Analyze a project directory
    Analyze {
        /// Path to project directory
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Type of analysis to perform
        #[arg(short, long)]
        analysis_type: Option<AnalysisType>,

        /// Output format
        #[arg(short, long, default_value = "human")]
        format: OutputFormat,

        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Tool management and testing
    Tools {
        #[command(subcommand)]
        action: ToolAction,
    },
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Show current configuration
    Show,
    /// Set configuration value
    Set {
        /// Configuration key (e.g., llm.provider)
        key: String,
        /// Configuration value
        value: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ToolAction {
    /// List available tools
    List,
    /// Test a specific tool
    Test {
        /// Name of the tool to test
        tool_name: String,
    },
}

#[derive(ValueEnum, Debug, Clone)]
pub enum AnalysisType {
    /// Full project analysis
    Full,
    /// Dependencies only
    Dependencies,
    /// Environment only
    Environment,
    /// Project structure only
    Structure,
}

#[derive(ValueEnum, Debug, Clone)]
pub enum OutputFormat {
    /// Human-readable output
    Human,
    /// JSON output
    Json,
    /// YAML output
    Yaml,
}

impl Default for AnalysisType {
    fn default() -> Self {
        Self::Full
    }
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Human
    }
}
