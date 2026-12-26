//! Serde helper distinguishing omitted JSON fields from explicit `null` on `PATCH` payloads.

use serde::{Deserialize, Deserializer};

/// Deserializes an optional nullable JSON string field:
/// - omitted -> `None`
/// - `null` -> `Some(None)`
/// - `"value"` -> `Some(Some("value"))`
pub fn deserialize_nullable_option<'de, D>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}
