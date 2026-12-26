//! Google OAuth 2.0 token exchange and OIDC ID token verification.

pub mod claims;
pub mod client;
pub mod exchange;
pub mod http_client;
pub mod nonce_verifier;

pub use claims::GoogleClaims;
pub use client::{GoogleOidcClient, build_google_client};
pub use exchange::exchange_and_verify_google_code;
pub use http_client::build_oidc_http_client;
pub use nonce_verifier::HashedNonceVerifier;
