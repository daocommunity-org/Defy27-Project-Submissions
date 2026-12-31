//! Reusable Serde deserialization helpers.

pub mod nullable_string;
pub mod nullable_uuid;

pub use nullable_string::deserialize_nullable_option;
pub use nullable_uuid::deserialize_nullable_uuid;
