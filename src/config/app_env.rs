//! Runtime environment mode (`APP_ENV`).

use serde::Deserialize;

/// Runtime environment controlling fail-closed error redaction and security guards.
///
/// Defaults to [`AppEnv::Production`] so missing configuration fails closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    /// Local development mode (emits detailed diagnostic error messages).
    Development,
    /// Production mode (redacts internal/diagnostic error details).
    #[default]
    Production,
}
