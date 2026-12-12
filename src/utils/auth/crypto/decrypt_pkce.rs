//! AES-256-GCM decryption for PKCE code verifiers.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use sha2::{Digest, Sha256};

/// Decrypts a PKCE verifier produced by `encrypt_pkce`.
pub fn decrypt_pkce(secret: &str, data: &[u8]) -> Result<String, String> {
    if data.len() < 12 {
        return Err("invalid pkce ciphertext".to_string());
    }
    let (nonce_bytes, ciphertext) = data.split_at(12);
    let digest = Sha256::digest(secret.as_bytes());
    let key = Key::<Aes256Gcm>::try_from(digest.as_slice()).expect("sha256 is 32 bytes");
    let cipher = Aes256Gcm::new(&key);
    let nonce = Nonce::try_from(nonce_bytes).map_err(|e| format!("invalid nonce length: {e}"))?;

    let plaintext = cipher
        .decrypt(&nonce, ciphertext)
        .map_err(|e| format!("failed to decrypt pkce verifier: {e}"))?;

    String::from_utf8(plaintext).map_err(|e| format!("invalid utf8 in pkce verifier: {e}"))
}
