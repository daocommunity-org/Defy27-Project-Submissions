//! Serde helper distinguishing omitted JSON fields from explicit `null` for UUID fields.

use serde::{Deserialize, Deserializer};
use uuid::Uuid;

/// Deserializes an optional nullable JSON UUID field:
/// - omitted -> `None`
/// - `null` -> `Some(None)`
/// - `"uuid"` -> `Some(Some(uuid))`
pub fn deserialize_nullable_uuid<'de, D>(deserializer: D) -> Result<Option<Option<Uuid>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<Uuid>::deserialize(deserializer).map(Some)
}
