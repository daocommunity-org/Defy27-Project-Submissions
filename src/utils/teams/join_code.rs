//! Cryptographically random team join-code generator.

use rand::Rng;

/// 32-character unambiguous uppercase alphabet (`256 % 32 == 0` -> zero modulo bias).
const JOIN_CODE_ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Length of generated team join codes.
pub const JOIN_CODE_LEN: usize = 10;

/// Generates a cryptographically random 10-character uppercase join code
/// using an unambiguous 32-character alphabet (no `0`, `1`, `I`, or `O`).
pub fn generate_join_code() -> String {
    let mut bytes = [0u8; JOIN_CODE_LEN];
    rand::rng().fill_bytes(&mut bytes);
    bytes
        .into_iter()
        .map(|b| JOIN_CODE_ALPHABET[(b & 0x1F) as usize] as char)
        .collect()
}
