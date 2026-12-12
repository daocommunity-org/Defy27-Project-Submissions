//! Google OAuth 2.0 token exchange and OIDC ID token verification.

pub mod claims;
pub mod exchange;

pub use claims::GoogleClaims;
pub use exchange::exchange_and_verify_google_code;
