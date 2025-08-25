use async_trait::async_trait;
use serde_json::json;
use std::collections::HashMap;
use std::net::TcpListener;
use std::process::Command;
use sysinfo::{CpuExt, System, SystemExt};

use crate::types::tool::{
    Tool, ToolCategory, ToolError, ToolInfo, ToolMetadata, ToolParams, ToolResult,
};

pub struct SystemInfo;

impl SystemInfo {
    pub fn new() -> Self {
        Self
    }

    /// Check if a command is available in PATH
    fn check_command_available(&self, command: &str) -> bool {
        Command::new(command)
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    /// Get version for a command
    fn get_command_version(&self, command: &str, version_flag: &str) -> Option<String> {
        Command::new(command)
            .arg(version_flag)
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout).ok()
                } else {
                    None
                }
            })
            .map(|s| s.trim().to_string())
    }

    /// Detect installed development runtimes
    fn detect_runtimes(&self) -> HashMap<String, RuntimeInfo> {
        let mut runtimes = HashMap::new();

        // Node.js ecosystem
        let node_available = self.check_command_available("node");
        let npm_available = self.check_command_available("npm");
        let yarn_available = self.check_command_available("yarn");
        let pnpm_available = self.check_command_available("pnpm");

        if node_available {
            let version = self.get_command_version("node", "--version")
                .map(|v| v.trim_start_matches('v').to_string());
            runtimes.insert("node".to_string(), RuntimeInfo {
                name: "Node.js".to_string(),
                available: true,
                version,
                path: self.get_command_path("node"),
            });
        } else {
            runtimes.insert("node".to_string(), RuntimeInfo {
                name: "Node.js".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if npm_available {
            let version = self.get_command_version("npm", "--version");
            runtimes.insert("npm".to_string(), RuntimeInfo {
                name: "NPM".to_string(),
                available: true,
                version,
                path: self.get_command_path("npm"),
            });
        } else {
            runtimes.insert("npm".to_string(), RuntimeInfo {
                name: "NPM".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if yarn_available {
            let version = self.get_command_version("yarn", "--version");
            runtimes.insert("yarn".to_string(), RuntimeInfo {
                name: "Yarn".to_string(),
                available: true,
                version,
                path: self.get_command_path("yarn"),
            });
        } else {
            runtimes.insert("yarn".to_string(), RuntimeInfo {
                name: "Yarn".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if pnpm_available {
            let version = self.get_command_version("pnpm", "--version");
            runtimes.insert("pnpm".to_string(), RuntimeInfo {
                name: "PNPM".to_string(),
                available: true,
                version,
                path: self.get_command_path("pnpm"),
            });
        } else {
            runtimes.insert("pnpm".to_string(), RuntimeInfo {
                name: "PNPM".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Python ecosystem
        let mut python_found = false;
        for python_cmd in &["python3", "python"] {
            if self.check_command_available(python_cmd) {
                let version = self.get_command_version(python_cmd, "--version")
                    .and_then(|v| v.split_whitespace().nth(1).map(|s| s.to_string()));
                runtimes.insert("python".to_string(), RuntimeInfo {
                    name: "Python".to_string(),
                    available: true,
                    version,
                    path: self.get_command_path(python_cmd),
                });
                python_found = true;
                break;
            }
        }
        if !python_found {
            runtimes.insert("python".to_string(), RuntimeInfo {
                name: "Python".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Python package managers
        if self.check_command_available("pip") {
            let version = self.get_command_version("pip", "--version")
                .and_then(|v| v.split_whitespace().nth(1).map(|s| s.to_string()));
            runtimes.insert("pip".to_string(), RuntimeInfo {
                name: "Pip".to_string(),
                available: true,
                version,
                path: self.get_command_path("pip"),
            });
        } else {
            runtimes.insert("pip".to_string(), RuntimeInfo {
                name: "Pip".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if self.check_command_available("pipenv") {
            let version = self.get_command_version("pipenv", "--version")
                .and_then(|v| v.split_whitespace().nth(1).map(|s| s.to_string()));
            runtimes.insert("pipenv".to_string(), RuntimeInfo {
                name: "Pipenv".to_string(),
                available: true,
                version,
                path: self.get_command_path("pipenv"),
            });
        } else {
            runtimes.insert("pipenv".to_string(), RuntimeInfo {
                name: "Pipenv".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if self.check_command_available("poetry") {
            let version = self.get_command_version("poetry", "--version")
                .and_then(|v| v.split_whitespace().nth(2).map(|s| s.to_string()));
            runtimes.insert("poetry".to_string(), RuntimeInfo {
                name: "Poetry".to_string(),
                available: true,
                version,
                path: self.get_command_path("poetry"),
            });
        } else {
            runtimes.insert("poetry".to_string(), RuntimeInfo {
                name: "Poetry".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Rust - Check for complete toolchain
        let rustc_available = self.check_command_available("rustc");
        let cargo_available = self.check_command_available("cargo");
        let rust_analyzer_available = self.check_command_available("rust-analyzer");
        let rustfmt_available = self.check_command_available("rustfmt");
        let clippy_available = Command::new("cargo")
            .arg("clippy")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);

        if rustc_available {
            let version = self.get_command_version("rustc", "--version")
                .and_then(|v| v.split_whitespace().nth(1).map(|s| s.to_string()));
            runtimes.insert("rust".to_string(), RuntimeInfo {
                name: "Rust".to_string(),
                available: true,
                version,
                path: self.get_command_path("rustc"),
            });
        } else {
            runtimes.insert("rust".to_string(), RuntimeInfo {
                name: "Rust".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Rust toolchain components
        if cargo_available {
            let version = self.get_command_version("cargo", "--version")
                .and_then(|v| v.split_whitespace().nth(1).map(|s| s.to_string()));
            runtimes.insert("cargo".to_string(), RuntimeInfo {
                name: "Cargo".to_string(),
                available: true,
                version,
                path: self.get_command_path("cargo"),
            });
        } else {
            runtimes.insert("cargo".to_string(), RuntimeInfo {
                name: "Cargo".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if rust_analyzer_available {
            runtimes.insert("rust-analyzer".to_string(), RuntimeInfo {
                name: "Rust Analyzer".to_string(),
                available: true,
                version: None, // rust-analyzer doesn't have a simple --version
                path: self.get_command_path("rust-analyzer"),
            });
        } else {
            runtimes.insert("rust-analyzer".to_string(), RuntimeInfo {
                name: "Rust Analyzer".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if rustfmt_available {
            let version = self.get_command_version("rustfmt", "--version")
                .and_then(|v| v.split_whitespace().nth(1).map(|s| s.to_string()));
            runtimes.insert("rustfmt".to_string(), RuntimeInfo {
                name: "Rustfmt".to_string(),
                available: true,
                version,
                path: self.get_command_path("rustfmt"),
            });
        } else {
            runtimes.insert("rustfmt".to_string(), RuntimeInfo {
                name: "Rustfmt".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        if clippy_available {
            runtimes.insert("clippy".to_string(), RuntimeInfo {
                name: "Clippy".to_string(),
                available: true,
                version: None, // clippy version is part of cargo clippy --version
                path: None, // clippy is a cargo subcommand
            });
        } else {
            runtimes.insert("clippy".to_string(), RuntimeInfo {
                name: "Clippy".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Go
        if self.check_command_available("go") {
            let version = self.get_command_version("go", "version")
                .and_then(|v| v.split_whitespace().nth(2).map(|s| s.trim_start_matches("go").to_string()));
            runtimes.insert("go".to_string(), RuntimeInfo {
                name: "Go".to_string(),
                available: true,
                version,
                path: self.get_command_path("go"),
            });
        } else {
            runtimes.insert("go".to_string(), RuntimeInfo {
                name: "Go".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Java
        if self.check_command_available("java") {
            let version = self.get_command_version("java", "--version")
                .or_else(|| self.get_command_version("java", "-version"))
                .and_then(|v| {
                    v.lines().next()
                        .and_then(|line| line.split_whitespace().nth(1))
                        .map(|s| s.trim_matches('"').to_string())
                });
            runtimes.insert("java".to_string(), RuntimeInfo {
                name: "Java".to_string(),
                available: true,
                version,
                path: self.get_command_path("java"),
            });
        } else {
            runtimes.insert("java".to_string(), RuntimeInfo {
                name: "Java".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Docker
        if self.check_command_available("docker") {
            let version = self.get_command_version("docker", "--version")
                .and_then(|v| v.split_whitespace().nth(2).map(|s| s.trim_end_matches(',').to_string()));
            runtimes.insert("docker".to_string(), RuntimeInfo {
                name: "Docker".to_string(),
                available: true,
                version,
                path: self.get_command_path("docker"),
            });
        } else {
            runtimes.insert("docker".to_string(), RuntimeInfo {
                name: "Docker".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        // Git
        if self.check_command_available("git") {
            let version = self.get_command_version("git", "--version")
                .and_then(|v| v.split_whitespace().nth(2).map(|s| s.to_string()));
            runtimes.insert("git".to_string(), RuntimeInfo {
                name: "Git".to_string(),
                available: true,
                version,
                path: self.get_command_path("git"),
            });
        } else {
            runtimes.insert("git".to_string(), RuntimeInfo {
                name: "Git".to_string(),
                available: false,
                version: None,
                path: None,
            });
        }

        runtimes
    }

    /// Get path to a command
    fn get_command_path(&self, command: &str) -> Option<String> {
        Command::new("which")
            .arg(command)
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout).ok()
                } else {
                    None
                }
            })
            .map(|s| s.trim().to_string())
    }

    /// Analyze environment variables for development
    fn analyze_environment(&self) -> HashMap<String, String> {
        let mut relevant_vars = HashMap::new();
        
        // Development-related environment variables
        let dev_vars = [
            "PATH", "HOME", "USER", "SHELL",
            "NODE_ENV", "PYTHONPATH", "GOPATH", "CARGO_HOME", "RUSTUP_HOME",
            "JAVA_HOME", "MAVEN_HOME", "GRADLE_HOME",
            "DOCKER_HOST", "DOCKER_CONFIG",
            "CI", "GITHUB_ACTIONS", "JENKINS_URL",
            "AWS_REGION", "AWS_DEFAULT_REGION",
            "PORT", "HOST", "DATABASE_URL",
        ];

        for var in &dev_vars {
            if let Ok(value) = std::env::var(var) {
                // Truncate very long values (like PATH)
                let display_value = if value.len() > 100 {
                    format!("{}... (truncated)", &value[..100])
                } else {
                    value
                };
                relevant_vars.insert(var.to_string(), display_value);
            }
        }

        relevant_vars
    }

    /// Check if ports are available
    fn check_ports(&self, ports: &[u16]) -> HashMap<u16, PortStatus> {
        let mut port_status = HashMap::new();
        
        for &port in ports {
            let status = if TcpListener::bind(format!("127.0.0.1:{}", port)).is_ok() {
                PortStatus {
                    available: true,
                    process: None,
                }
            } else {
                PortStatus {
                    available: false,
                    process: self.get_process_using_port(port),
                }
            };
            port_status.insert(port, status);
        }

        port_status
    }

    /// Get process using a port (simplified implementation)
    fn get_process_using_port(&self, port: u16) -> Option<String> {
        // Try to get process info using netstat or lsof
        Command::new("lsof")
            .args(&["-i", &format!(":{}", port), "-t"])
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout).ok()
                } else {
                    None
                }
            })
            .and_then(|pid| {
                Command::new("ps")
                    .args(&["-p", &pid.trim(), "-o", "comm="])
                    .output()
                    .ok()
                    .and_then(|output| {
                        if output.status.success() {
                            String::from_utf8(output.stdout).ok()
                        } else {
                            None
                        }
                    })
            })
            .map(|s| s.trim().to_string())
    }
}

#[derive(Debug, Clone)]
struct RuntimeInfo {
    name: String,
    available: bool,
    version: Option<String>,
    path: Option<String>,
}

#[derive(Debug, Clone)]
struct PortStatus {
    available: bool,
    process: Option<String>,
}

#[async_trait]
impl Tool for SystemInfo {
    async fn execute(&self, params: ToolParams) -> Result<ToolResult, ToolError> {
        let start_time = std::time::Instant::now();

        // Determine analysis mode from parameters
        let analysis_mode = params.parameters.get("mode")
            .and_then(|v| v.as_str())
            .unwrap_or("full");

        let mut sys = System::new_all();
        sys.refresh_all();

        let mut result_data = json!({
            "os": {
                "name": sys.name().unwrap_or_default(),
                "version": sys.os_version().unwrap_or_default(),
                "arch": std::env::consts::ARCH,
            },
            "memory": {
                "total": sys.total_memory(),
                "available": sys.available_memory(),
                "used": sys.used_memory(),
            },
            "cpu": {
                "count": sys.cpus().len(),
                "brand": sys.cpus().first().map(|cpu| cpu.brand()).unwrap_or("Unknown"),
            }
        });

        // Add enhanced analysis based on mode
        match analysis_mode {
            "full" | "development" => {
                // Add runtime detection
                let runtimes = self.detect_runtimes();
                let runtime_json: serde_json::Value = runtimes.iter()
                    .map(|(key, info)| {
                        (key.clone(), json!({
                            "name": info.name,
                            "available": info.available,
                            "version": info.version,
                            "path": info.path
                        }))
                    })
                    .collect::<serde_json::Map<String, serde_json::Value>>()
                    .into();

                // Add environment analysis
                let env_vars = self.analyze_environment();

                // Add port checking for common development ports
                let common_ports = [3000, 8000, 8080, 8888, 5000, 9000, 4000, 3001];
                let port_status = self.check_ports(&common_ports);
                let ports_json: serde_json::Value = port_status.iter()
                    .map(|(port, status)| {
                        (port.to_string(), json!({
                            "available": status.available,
                            "process": status.process
                        }))
                    })
                    .collect::<serde_json::Map<String, serde_json::Value>>()
                    .into();

                // Merge all data
                if let serde_json::Value::Object(ref mut map) = result_data {
                    map.insert("runtimes".to_string(), runtime_json);
                    map.insert("environment".to_string(), serde_json::Value::Object(
                        env_vars.into_iter().map(|(k, v)| (k, serde_json::Value::String(v))).collect()
                    ));
                    map.insert("ports".to_string(), ports_json);
                }
            }
            "runtimes" => {
                let runtimes = self.detect_runtimes();
                let runtime_json: serde_json::Value = runtimes.iter()
                    .map(|(key, info)| {
                        (key.clone(), json!({
                            "name": info.name,
                            "available": info.available,
                            "version": info.version,
                            "path": info.path
                        }))
                    })
                    .collect::<serde_json::Map<String, serde_json::Value>>()
                    .into();

                if let serde_json::Value::Object(ref mut map) = result_data {
                    map.insert("runtimes".to_string(), runtime_json);
                }
            }
            "environment" => {
                let env_vars = self.analyze_environment();
                if let serde_json::Value::Object(ref mut map) = result_data {
                    map.insert("environment".to_string(), serde_json::Value::Object(
                        env_vars.into_iter().map(|(k, v)| (k, serde_json::Value::String(v))).collect()
                    ));
                }
            }
            "ports" => {
                let ports_to_check: Vec<u16> = params.parameters.get("ports")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_u64().map(|n| n as u16)).collect())
                    .unwrap_or_else(|| vec![3000, 8000, 8080, 8888, 5000, 9000, 4000, 3001]);

                let port_status = self.check_ports(&ports_to_check);
                let ports_json: serde_json::Value = port_status.iter()
                    .map(|(port, status)| {
                        (port.to_string(), json!({
                            "available": status.available,
                            "process": status.process
                        }))
                    })
                    .collect::<serde_json::Map<String, serde_json::Value>>()
                    .into();

                if let serde_json::Value::Object(ref mut map) = result_data {
                    map.insert("ports".to_string(), ports_json);
                }
            }
            _ => {
                // Basic mode - just system info (already included above)
            }
        }

        let execution_time = start_time.elapsed().as_millis() as u64;

        let metadata = ToolMetadata {
            tool_name: self.info().name,
            execution_time_ms: execution_time,
            timestamp: chrono::Utc::now(),
            confidence: 1.0,
            cost_estimate: None,
        };

        Ok(ToolResult::success(&self.info().name, result_data).with_metadata(metadata))
    }

    fn info(&self) -> ToolInfo {
        ToolInfo {
            name: "sys_info".to_string(),
            description: "Get comprehensive system information including OS, hardware, development runtimes, environment variables, and port availability".to_string(),
            category: ToolCategory::System,
            cost_estimate: None,
        }
    }

    async fn test(&self) -> Result<bool, ToolError> {
        // Test basic system info collection
        let mut sys = System::new_all();
        sys.refresh_all();
        
        // Verify we can get basic system info
        let has_os_info = sys.name().is_some();
        let has_cpu_info = !sys.cpus().is_empty();
        let has_memory_info = sys.total_memory() > 0;
        
        Ok(has_os_info && has_cpu_info && has_memory_info)
    }
}
