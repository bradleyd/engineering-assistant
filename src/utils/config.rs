use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub llm: LLMConfig,
    pub analysis: AnalysisConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    pub provider: String,
    pub api_key: Option<String>,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub max_depth: u32,
    pub ignore_patterns: Vec<String>,
    pub max_file_size: String,
    pub parallel_tools: u32,
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub format: String,
    pub color: bool,
    pub progress: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            llm: LLMConfig {
                provider: "ollama".to_string(),
                api_key: None,
                model: "llama3.2:1b".to_string(),
                max_tokens: 4000,
                temperature: 0.1,
                base_url: Some("http://localhost:11434".to_string()),
            },
            analysis: AnalysisConfig {
                max_depth: 10,
                ignore_patterns: vec![
                    ".git".to_string(),
                    "node_modules".to_string(),
                    "target".to_string(),
                    ".venv".to_string(),
                    "__pycache__".to_string(),
                ],
                max_file_size: "10MB".to_string(),
                parallel_tools: 4,
                timeout_seconds: 300,
            },
            output: OutputConfig {
                format: "human".to_string(),
                color: true,
                progress: true,
            },
        }
    }
}

impl Config {
    pub fn load(config_path: &Option<PathBuf>) -> Result<Self> {
        let mut config = Config::default();

        // Load from config file if provided or found
        if let Some(path) = config_path {
            config = Self::load_from_file(path)?;
        } else if let Some(path) = Self::find_config_file() {
            config = Self::load_from_file(&path)?;
        }

        // Override with environment variables
        config.apply_env_overrides();

        Ok(config)
    }

    fn load_from_file(path: &Path) -> Result<Self> {
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        toml::from_str(&contents)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))
    }

    fn find_config_file() -> Option<PathBuf> {
        // Check user config directory
        if let Some(config_dir) = dirs::config_dir() {
            let user_config = config_dir.join("engineering-assistant").join("config.toml");
            if user_config.exists() {
                return Some(user_config);
            }
        }

        // Check system config directory
        let system_config = PathBuf::from("/etc/engineering-assistant/config.toml");
        if system_config.exists() {
            return Some(system_config);
        }

        None
    }

    fn apply_env_overrides(&mut self) {
        // LLM configuration
        if let Ok(provider) = std::env::var("EA_LLM_PROVIDER") {
            self.llm.provider = provider;
        }
        if let Ok(api_key) = std::env::var("EA_LLM_API_KEY") {
            self.llm.api_key = Some(api_key);
        }
        if let Ok(model) = std::env::var("EA_LLM_MODEL") {
            self.llm.model = model;
        }

        // Analysis configuration
        if let Ok(max_depth) = std::env::var("EA_ANALYSIS_MAX_DEPTH") {
            if let Ok(depth) = max_depth.parse() {
                self.analysis.max_depth = depth;
            }
        }
    }

    pub fn set(&self, key: &str, value: &str) -> Result<()> {
        // This would typically save to a config file
        // For now, just validate the key format
        let parts: Vec<&str> = key.split('.').collect();
        if parts.len() != 2 {
            anyhow::bail!("Config key must be in format 'section.key'");
        }

        match parts[0] {
            "llm" | "analysis" | "output" => {
                println!("Would set {}.{} = {}", parts[0], parts[1], value);
                Ok(())
            }
            _ => anyhow::bail!("Unknown config section: {}", parts[0]),
        }
    }

    pub fn display(&self) -> String {
        toml::to_string_pretty(self).unwrap_or_else(|_| "Failed to serialize config".to_string())
    }
}

