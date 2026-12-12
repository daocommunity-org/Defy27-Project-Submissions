# Auth Utils (`src/utils/auth/`)

Cryptographic, cookie, and Google OIDC helpers organized one-item-per-file.

## Subfolders

- `cookies/` — `session_name.rs` (`session_cookie_name`), `oauth_bind_name.rs` (`oauth_bind_cookie_name`), `build.rs` (`build_cookie`)
- `crypto/` — `random_token.rs`, `sha256.rs`, `pkce_challenge.rs`, `encrypt_pkce.rs`, `decrypt_pkce.rs`
- `google/` — `claims.rs` (`GoogleClaims`), `exchange.rs` (`exchange_and_verify_google_code`)
