//! Project public slug generator (stable kebab-case prefix + random hex suffix).

use rand::Rng;

/// Generates a unique-friendly lowercase URL slug from an optional project name.
pub fn generate_project_slug(name: Option<&str>) -> String {
    let mut raw_bytes = [0u8; 4];
    rand::rng().fill_bytes(&mut raw_bytes);
    let suffix: String = raw_bytes.iter().map(|b| format!("{b:02x}")).collect();

    let mut prefix = String::new();
    if let Some(name) = name {
        let mut last_dash = false;
        for ch in name.trim().chars() {
            if ch.is_ascii_alphanumeric() {
                prefix.push(ch.to_ascii_lowercase());
                last_dash = false;
            } else if !last_dash && !prefix.is_empty() {
                prefix.push('-');
                last_dash = true;
            }
            if prefix.len() >= 60 {
                break;
            }
        }
        while prefix.ends_with('-') {
            prefix.pop();
        }
    }

    if prefix.is_empty() {
        format!("project-{suffix}")
    } else {
        format!("{prefix}-{suffix}")
    }
}
