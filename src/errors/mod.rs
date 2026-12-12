//! Centralized application error types and standard JSON error envelope.

pub mod app_error;
pub mod field_error;
pub mod into_response;

pub use app_error::{AppError, AppResult};
pub use field_error::FieldError;
