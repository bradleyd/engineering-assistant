pub mod traits;
pub mod rust;
pub mod nodejs;
pub mod python;
pub mod go;

use std::sync::Arc;

use crate::types::project::ProjectType;
use traits::LanguageHandler;

/// Factory function to create the appropriate language handler
pub fn create_handler(project_type: &ProjectType) -> Option<Arc<dyn LanguageHandler>> {
    match project_type {
        ProjectType::Rust => Some(Arc::new(rust::RustHandler::new())),
        ProjectType::NodeJs => Some(Arc::new(nodejs::NodeJSHandler::new())),
        ProjectType::Python => Some(Arc::new(python::PythonHandler::new())),
        ProjectType::Go => Some(Arc::new(go::GoHandler::new())),
        _ => None, // For now, unsupported project types return None
    }
}

/// Get all available language handlers
pub fn get_all_handlers() -> Vec<Arc<dyn LanguageHandler>> {
    vec![
        Arc::new(rust::RustHandler::new()),
        Arc::new(nodejs::NodeJSHandler::new()),
        Arc::new(python::PythonHandler::new()),
        Arc::new(go::GoHandler::new()),
    ]
}

pub use traits::{SystemToolData, RuntimeStatus};