//! AES-256-GCM encryption for PKCE code verifiers.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use rand::Rng;
use sha2::{Digest, Sha256};

/// Encrypts a PKCE verifier with AES-256-GCM, returning `nonce (12B) || ciphertext`.
pub fn encrypt_pkce(secret: &str, plaintext: &str) -> Result<Vec<u8>, String> {
    let digest = Sha256::digest(secret.as_bytes());
    let key = Key::<Aes256Gcm>::try_from(digest.as_slice()).expect("sha256 is 32 bytes");
    let cipher = Aes256Gcm::new(&key);

    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::try_from(nonce_bytes.as_slice())
        .map_err(|e| format!("invalid nonce length: {e}"))?;

    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_bytes())
        .map_err(|e| format!("failed to encrypt pkce verifier: {e}"))?;

    let mut out = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}
