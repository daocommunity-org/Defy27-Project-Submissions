//! Validates and normalizes smart contract `deployments` entries (`0..=15`).

use std::collections::HashSet;

use crate::dto::v1::projects::DeploymentDto;
use crate::errors::FieldError;
use crate::utils::validation::{validate_https_url, validate_trimmed_required};

const MAX_DEPLOYMENTS: usize = 15;

/// Normalizes smart contract deployment entries, appending validation or duplicate errors to `fields`.
pub fn normalize_deployments(
    items: Vec<DeploymentDto>,
    fields: &mut Vec<FieldError>,
) -> Vec<DeploymentDto> {
    if items.len() > MAX_DEPLOYMENTS {
        fields.push(FieldError {
            path: "deployments".to_string(),
            code: "max_items".to_string(),
            message: format!("Must contain at most {MAX_DEPLOYMENTS} deployments"),
        });
        return Vec::new();
    }

    let mut out = Vec::with_capacity(items.len());
    let mut seen = HashSet::with_capacity(items.len());
    for (idx, item) in items.into_iter().enumerate() {
        let mut item_fields = Vec::new();
        let contract_name = validate_trimmed_required(
            Some(item.contract_name),
            "contractName",
            80,
            &mut item_fields,
        );
        let contract_address = validate_trimmed_required(
            Some(item.contract_address),
            "contractAddress",
            128,
            &mut item_fields,
        );
        let chain = validate_trimmed_required(Some(item.chain), "chain", 60, &mut item_fields);
        let explorer_url = match item.explorer_url {
            None => None,
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    match validate_https_url(trimmed) {
                        Ok(u) => Some(u),
                        Err(msg) => {
                            item_fields.push(FieldError {
                                path: "explorerUrl".to_string(),
                                code: "url".to_string(),
                                message: msg.to_string(),
                            });
                            None
                        }
                    }
                }
            }
        };

        if !item_fields.is_empty() {
            for mut err in item_fields {
                err.path = format!("deployments[{idx}].{}", err.path);
                fields.push(err);
            }
            continue;
        }

        let contract_name = contract_name.expect("validated contract_name");
        let contract_address = contract_address.expect("validated contract_address");
        let chain = chain.expect("validated chain");
        let dedup_key = (
            chain.to_ascii_lowercase(),
            format!("{:?}", item.network),
            contract_address.to_ascii_lowercase(),
        );
        if !seen.insert(dedup_key) {
            fields.push(FieldError {
                path: format!("deployments[{idx}].contractAddress"),
                code: "duplicate".to_string(),
                message: "Duplicate deployment for this chain, network, and address".to_string(),
            });
            continue;
        }

        out.push(DeploymentDto {
            contract_name,
            contract_address,
            chain,
            network: item.network,
            explorer_url,
        });
    }
    out
}
