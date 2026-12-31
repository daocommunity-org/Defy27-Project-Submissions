//! SHA-256 digest helper.

use sha2::{Digest, Sha256};

/// Computes the raw 32-byte SHA-256 digest of `input`.
pub fn sha256_bytes(input: &str) -> Vec<u8> {
    Sha256::digest(input.as_bytes()).to_vec()
}
