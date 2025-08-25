use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectType {
    Unknown,
    NodeJs,
    Python,
    Rust,
    Go,
    Java,
    CSharp,
    Cpp,
    Ruby,
    Php,
    Mixed,
}

impl std::fmt::Display for ProjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectType::Unknown => write!(f, "Unknown"),
            ProjectType::NodeJs => write!(f, "Node.js"),
            ProjectType::Python => write!(f, "Python"),
            ProjectType::Rust => write!(f, "Rust"),
            ProjectType::Go => write!(f, "Go"),
            ProjectType::Java => write!(f, "Java"),
            ProjectType::CSharp => write!(f, "C#"),
            ProjectType::Cpp => write!(f, "C++"),
            ProjectType::Ruby => write!(f, "Ruby"),
            ProjectType::Php => write!(f, "PHP"),
            ProjectType::Mixed => write!(f, "Mixed"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Technology {
    pub name: String,
    pub version: Option<String>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub name: String,
    pub version: Option<String>,
    pub required: bool,
    pub missing: bool,
    pub source: String, // package.json, requirements.txt, etc.
}
