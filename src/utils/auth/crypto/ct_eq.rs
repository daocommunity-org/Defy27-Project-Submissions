//! Constant-time byte slice equality comparison backed by `subtle`.

use subtle::ConstantTimeEq;

/// Compares two byte slices in constant time using `subtle::ConstantTimeEq`.
///
/// Returns `false` if lengths differ (hash outputs in this crate are fixed 32 bytes).
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.ct_eq(b).into()
}
