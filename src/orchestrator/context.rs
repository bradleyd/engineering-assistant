use crate::utils::Config;
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;

pub struct ContextManager {
    config: Arc<Config>,
}

impl ContextManager {
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    pub async fn create_context(&self, path: &Path) -> Result<AnalysisContext> {
        Ok(AnalysisContext {
            project_path: path.to_path_buf(),
        })
    }
}

pub struct AnalysisContext {
    pub project_path: std::path::PathBuf,
}
