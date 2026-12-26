# Auth Crypto Utils (`src/utils/auth/crypto/`)

One-function-per-file cryptographic helpers re-exported from [`mod.rs`](./mod.rs).

| File | Signature | Description |
| :--- | :--- | :--- |
| [`random_token.rs`](./random_token.rs) | `pub fn random_token(num_bytes: usize) -> String` | Generates `num_bytes` of CSPRNG bytes encoded as unpadded base64url |
| [`sha256.rs`](./sha256.rs) | `pub fn sha256_bytes(input: &str) -> Vec<u8>` | Computes the raw 32-byte SHA-256 digest of `input` |
| [`ct_eq.rs`](./ct_eq.rs) | `pub fn ct_eq(a: &[u8], b: &[u8]) -> bool` | Compares two byte slices in constant time with respect to their contents |
| [`encrypt_pkce.rs`](./encrypt_pkce.rs) | `pub fn encrypt_pkce(secret: &str, plaintext: &str) -> Result<Vec<u8>, String>` | Encrypts a PKCE verifier with AES-256-GCM (`nonce (12B) \|\| ciphertext`) |
| [`decrypt_pkce.rs`](./decrypt_pkce.rs) | `pub fn decrypt_pkce(secret: &str, data: &[u8]) -> Result<String, String>` | Decrypts an AES-256-GCM payload produced by `encrypt_pkce` |
