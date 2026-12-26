//! Constant-time byte slice equality comparison.

/// Compares two byte slices in constant time with respect to their contents.
///
/// Returns `false` immediately if lengths differ (hash outputs in this crate are fixed 32 bytes).
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
