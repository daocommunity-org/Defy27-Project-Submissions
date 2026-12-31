# Google OIDC Utils (`src/utils/auth/google/`)

One-item-per-file Google OpenID Connect helpers built on `openidconnect` v4, re-exported from [`mod.rs`](./mod.rs).

| File | Export | Description |
| :--- | :--- | :--- |
| [`claims.rs`](./claims.rs) | `GoogleClaims` | Verified identity claims (`issuer`, `subject`, `email`, `name`, `picture`) |
| [`http_client.rs`](./http_client.rs) | `build_oidc_http_client()` | Builds an SSRF-safe async HTTP client with redirects disabled (`Policy::none()`), 5s connect timeout, and 10s request timeout |
| [`client.rs`](./client.rs) | `GoogleOidcClient`, `build_google_client(config, http_client)` | Discovers Google's OIDC metadata/JWKS (`https://accounts.google.com`) and constructs the configured `CoreClient` |
| [`nonce_verifier.rs`](./nonce_verifier.rs) | `HashedNonceVerifier` | Implements `openidconnect::NonceVerifier` against the SHA-256 `nonce_hash` stored in PostgreSQL |
| [`exchange.rs`](./exchange.rs) | `exchange_and_verify_google_code(state, code, pkce_verifier, expected_nonce_hash)` | Exchanges the OAuth authorization code with PKCE, verifies the OIDC `id_token` (`iss`, `aud`, `exp`, `nonce`, `email_verified`), refreshes JWKS once (60s cooldown) only on `SignatureVerification` errors, and returns `GoogleClaims` |
