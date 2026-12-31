# Auth Utils (`src/utils/auth/`)

Cryptographic, cookie, and Google OIDC helpers organized one-item-per-file.

## Subfolders

- [`cookies/`](./cookies/README.md) — `session_name.rs` (`session_cookie_name`), `oauth_bind_name.rs` (`oauth_bind_cookie_name`), `build.rs` (`build_cookie`)
- [`crypto/`](./crypto/README.md) — `random_token.rs`, `sha256.rs`, `ct_eq.rs`, `encrypt_pkce.rs`, `decrypt_pkce.rs`
- [`google/`](./google/README.md) — `claims.rs`, `http_client.rs`, `client.rs`, `nonce_verifier.rs`, `exchange.rs` (built on `openidconnect`)
