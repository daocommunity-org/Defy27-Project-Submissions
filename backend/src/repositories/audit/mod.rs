//! Repository module for append-only `audit_logs`.

pub mod insert;

pub use insert::insert_audit_log;
