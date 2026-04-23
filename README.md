# device-flow

A CLI tool that authenticates with Google using the [OAuth 2.0 Device Authorization Grant](https://datatracker.ietf.org/doc/html/rfc8628) (RFC 8628). Designed for headless or input-constrained environments where a browser can't be opened on the same machine.

After authorization, the tool verifies the RS256 signature of Google's `id_token` against the Google JWKS endpoint and prints the decoded JWT claims alongside the raw token string.

## Prerequisites

You need a Google OAuth2 client ID and secret configured for **TVs and Limited Input devices**. See [GOOGLE_SETUP.md](GOOGLE_SETUP.md) for step-by-step instructions.

## Build

```bash
cargo build --release
```

## Usage

### Device flow (first-time auth)

```bash
cargo run -- --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Or via environment variables:

```bash
export GOOGLE_CLIENT_ID=YOUR_CLIENT_ID
export GOOGLE_CLIENT_SECRET=YOUR_CLIENT_SECRET
cargo run
```

The tool prints a URL and a short code:

```
Open : https://www.google.com/device
Code : ABCD-1234
Waiting for authorization...
```

Open the URL in any browser, enter the code, and approve the consent screen. Once authorized:

```
Signature verified (RS256, Google JWKS)

=== Token Claims ===
  sub: 123456789
  email: you@example.com
  name: Your Name
  iat: 2026-04-23 14:00:00 CEST
  exp: 2026-04-23 15:00:00 CEST

=== Raw id_token ===
eyJhbGciOiJSUzI1NiIsImtpZCI6Ii...

=== Refresh Token ===
1//0g...
```

The refresh token is also saved to `~/.config/device-flow/refresh_token`.

### Re-authenticate using saved refresh token

```bash
cargo run -- --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET --refresh-token
```

### Custom scopes

```bash
cargo run -- --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET --scopes "openid email"
```

Default scopes: `openid email profile`.
