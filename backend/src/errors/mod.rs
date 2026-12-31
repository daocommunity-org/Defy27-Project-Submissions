//! Centralized application error types and standard JSON error envelope.

pub mod app_error;
pub mod dev_error_context;
pub mod envelope;
pub mod field_error;
pub mod into_response;

pub use app_error::{AppError, AppResult};
pub use dev_error_context::DevErrorContext;
pub use envelope::{ErrorBody, ErrorEnvelope};
pub use field_error::FieldError;
