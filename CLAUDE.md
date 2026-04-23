# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build          # compile
cargo run -- --client-id <ID> --client-secret <SEC>   # run
cargo check          # fast type-check without linking
cargo clippy         # lint
```

Credentials can also come from env vars:
```bash
GOOGLE_CLIENT_ID=<ID> GOOGLE_CLIENT_SECRET=<SEC> cargo run
```

Use `--refresh-token` to skip the device flow and reuse the previously saved refresh token:
```bash
cargo run -- --client-id <ID> --client-secret <SEC> --refresh-token
```

## Architecture

Three-file Rust CLI (`src/`):

- **`main.rs`** — `clap` arg parsing, orchestrates the flow: request device code → display URL/code to user → poll for token → verify/decode and print claims + raw JWT. Also manages refresh token persistence: tokens are saved to `~/.config/device-flow/refresh_token` after a successful device flow, and loaded from there when `--refresh-token` is passed.
- **`auth.rs`** — Three functions implementing RFC 8628 Device Authorization Grant against Google:
  - `request_device_code` POSTs to `https://oauth2.googleapis.com/device/code`
  - `poll_for_token` polls `https://oauth2.googleapis.com/token` handling `authorization_pending`, `slow_down`, `expired_token`, `access_denied`
  - `refresh_access_token` exchanges a saved refresh token for a new `id_token`
- **`token.rs`** — RS256 JWT verification and pretty-printing. `verify_and_decode` fetches Google's JWKS from `https://www.googleapis.com/oauth2/v3/certs`, matches on `kid`, and verifies the signature, audience, and issuer using the `jsonwebtoken` crate before returning the claims as `serde_json::Value`. Timestamp claims (`exp`, `iat`, `auth_time`) are rendered as human-readable local time strings via `chrono`.

Uses `reqwest` in **blocking** mode (no async runtime needed). Google returns an `id_token` (JWT) in the token response — this is what gets verified, decoded, and displayed alongside the raw string.

See `GOOGLE_SETUP.md` for instructions on creating the required Google Cloud OAuth credentials.
