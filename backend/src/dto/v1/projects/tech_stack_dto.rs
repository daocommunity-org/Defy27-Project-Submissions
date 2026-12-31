//! Categorized 6-bucket tech stack stored in `projects.tech_stack`.

use serde::{Deserialize, Serialize};

/// Separated tech stack categories for a blockchain hackathon project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TechStackDto {
    /// Programming languages (required `1..=10` on submit).
    #[serde(default)]
    pub languages: Vec<String>,
    /// Frameworks & libraries (`0..=15`).
    #[serde(default)]
    pub frameworks: Vec<String>,
    /// Web3 protocols, SDKs & infrastructure (`0..=15`).
    #[serde(default)]
    pub web3_tech: Vec<String>,
    /// AI & ML models, frameworks, and tools (`0..=15`).
    #[serde(default)]
    pub ai_and_ml: Vec<String>,
    /// Databases, storage, cloud & hosting (`0..=15`).
    #[serde(default)]
    pub databases_and_infra: Vec<String>,
    /// Any other tools (`0..=15`).
    #[serde(default)]
    pub other_tools: Vec<String>,
}
