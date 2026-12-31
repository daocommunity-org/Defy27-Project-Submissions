//! Blockchain contract deployment item stored in `projects.deployments`.

use serde::{Deserialize, Serialize};

use crate::models::enums::DeploymentNetwork;

/// Deployed smart contract / program record attached to a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeploymentDto {
    /// Contract or program name (`1..=80` chars).
    pub contract_name: String,
    /// On-chain address or program ID (`1..=128` chars).
    pub contract_address: String,
    /// Target blockchain name (`1..=60` chars, e.g. `"Base"`, `"Solana"`).
    pub chain: String,
    /// Deployment environment (`MAINNET`, `TESTNET`, or `LOCALNET`).
    pub network: DeploymentNetwork,
    /// Optional block-explorer HTTPS URL (`<= 2048` chars).
    #[serde(default)]
    pub explorer_url: Option<String>,
}
