//! SHA-256 hashed OIDC nonce verifier for `openidconnect`.

use openidconnect::{Nonce, NonceVerifier};

use crate::utils::auth::crypto::{ct_eq, sha256_bytes};

/// Verifies an OIDC `nonce` claim against a precomputed SHA-256 hash stored in PostgreSQL.
pub struct HashedNonceVerifier<'a>(pub &'a [u8]);

impl NonceVerifier for HashedNonceVerifier<'_> {
    fn verify(self, nonce: Option<&Nonce>) -> Result<(), String> {
        let Some(nonce) = nonce else {
            return Err("id_token missing nonce".to_string());
        };
        if ct_eq(&sha256_bytes(nonce.secret()), self.0) {
            Ok(())
        } else {
            Err("id_token nonce mismatch".to_string())
        }
    }
}
