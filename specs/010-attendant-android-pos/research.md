# Research: Attendant Android POS with Stock Tracking

Framework facts are from the installed laravel-rust 0.2.0 docs (`authentication.md` "Stateless
authentication", `deployment.md`, `rate-limiting.md`, `database.md` "Transactions") and its source.

## R1. App authentication: device token + attendant session token

- **Decision**: Two opaque tokens, each `str::random(40)`, stored only as SHA-256 hex.
  - *Device token*: issued once when an enrolment code is redeemed; identifies the device for the
    sign-in call only. Kept on the device encrypted with a Keystore key.
  - *Session token*: issued by `POST /sessions` (device token + username + password); sent as
    `Authorization: Bearer` on every other call; held in memory only.
  - A `RequestGuard` (`AttendantTokens` in `src/http/guards.rs`) hashes the bearer, loads the live
    `phone_sessions` row, and requires: session not ended, device not revoked, user enabled and an
    attendant of the device's shop, idle < 15 min. It then stamps `last_active_ms`. Routes use
    `Authenticate::via::<AttendantTokens>()`.
- **Rationale**: The framework has no token tables, only `RequestGuard` + `bearer_token()` with a
  hash-lookup example. Separating the device token from the session lets revocation (device) and
  sign-out/idle/disable (session) act independently, and keeps the long-lived secret off the wire
  except at sign-in.
- **Alternatives**: Cookie sessions over the API (the owner API does this today) — cookie jars,
  CSRF-free JSON and idle tracking via session keys are awkward on Android and tie the device to a
  browser concept. Signed JWTs — need revocation lists anyway; no gain on a LAN with one server.

## R2. Transport security on the shop LAN

- **Decision**: An in-process TLS front, started at boot once an owner exists: a hyper server on
  tokio-rustls listening on `WATTLARK_TLS_PORT` (default 8721, `0.0.0.0`), terminating TLS and
  forwarding each request to the app's own HTTP listener on `127.0.0.1:SERVER_PORT` with
  `X-Forwarded-For`/`X-Forwarded-Proto` overwritten from the real peer. The app trusts proxies only
  from `127.0.0.1/32` and `::1/128` (`trust_proxies`).
  - Certificate: self-signed, generated with rcgen on first start into
    `$WATTLARK_DATA/tls/{cert,key}.pem` (key file mode 0600), ECDSA P-256, 10-year validity. The
    pin is SHA-256 of the SubjectPublicKeyInfo, shown on the owner's device screen.
  - The app trusts only a certificate whose SPKI hash equals the pin and skips hostname checks
    (the shop server's IP may change); it never falls back to system CAs or plain HTTP.
- **Rationale**: Passwords and tokens otherwise cross Wi-Fi in clear. The framework serves plain
  HTTP only (no TLS settings in `Server` config). A front inside the binary keeps the
  single-binary install. Forwarding with `X-Forwarded-For` keeps `request.ip()` truthful, so
  `loopback_only` still means "on the server machine" and throttling keys by the phone's IP.
- **Alternatives**: Caddy/nginx in front — second program to install and run; breaks "single
  binary". Boot the app and serve `Application::into_router()` ourselves on both listeners —
  `serve()` consumes the app and runs boot checks and `finish()` on shutdown that are
  crate-private; reimplementing them risks the recorder's clean shutdown. Raw TCP proxy after TLS —
  every request would look like loopback, defeating `loopback_only`. Plain HTTP with app-level
  encryption — reinventing TLS.
- **Risk / spike**: first task proves the front (TLS handshake, forwarding, streaming the live feed,
  graceful stop with the server). Fallback if blocked: documented Caddy sidecar in `compose.yaml`.
- **Spike result (2026-12-15, T001)**: go. `src/support/tls_front` (hyper 1 + tokio-rustls, ring)
  terminates TLS, overwrites `X-Forwarded-For` with the real peer and sets `X-Forwarded-Proto:
  https`, streams chunks as they come, and on stop drains open connections for at most 5 s before
  cutting a live feed (`tests/f010_tls_front.rs`). No Caddy fallback needed.

## R3. Pin distribution at enrolment

- **Decision**: The owner's phones screen shows a QR code (SVG via the `qrcode` crate, rendered
  server-side, no internet) encoding `wattlark://enrol?h=<host:tlsport>&c=<code>&p=<spki-sha256>`.
  The app scans it with CameraX + ML Kit barcode scanning (bundled model, works offline). A typed
  fallback takes host and code; the app then shows the server's fingerprint in groups of four and
  the attendant must confirm it matches the screen before redeeming the code.
- **Rationale**: Scanning carries the pin out-of-band, so a rogue device on the LAN cannot sit in
  the middle during enrolment. The fallback keeps enrolment possible without a camera.
- **Alternatives**: Trust-on-first-use without comparison — open to a man in the middle at the one
  moment that matters. ZXing embedded — workable; ML Kit bundled is better maintained and also
  offline.

## R4. Enrolment codes

- **Decision**: 8 characters from an unambiguous base32 alphabet, shown as `XXXX-XXXX`; stored as
  SHA-256; expires 10 minutes after creation; single use (`used_by_phone_id` set in the redeeming
  transaction); redemption throttled 10/min per IP. Creating a new code for a shop does not void
  older unused ones (each expires on its own).
- **Rationale**: 40 bits plus 10-minute expiry and throttling is far beyond guessable on a LAN, and
  short enough to type.

## R5. Stock ledger shape

- **Decision**: One `stock_entries` table, insert-only. Each entry has a signed `delta`; a count
  stores `counted` and `expected` and `delta = counted − expected`. Units on hand = `SUM(delta)`
  over the item's entries. `expected` for a count is computed inside the write transaction.
- **Rationale**: FR-012 ("last count plus entries since") is identical to the plain sum when counts
  carry their variance as delta, so there is no running-balance column to keep honest and nothing
  to update. SQLite serialises writers, so the in-transaction sum is exact.
- **Alternatives**: A balance column on the item — a mutable number beside an append-only ledger,
  needs triggers to keep it right; on-hand snapshots — premature at a few hundred entries a day.

## R6. Stock moved by sales and voids

- **Decision**: `actions::sales::record` inserts one `sold` entry (delta −qty) per product line in
  the same transaction as the sale; `actions::void_decisions::store` inserts one `voided_back`
  entry (delta +qty) per product line when the outcome is approve. Both carry `sale_id`
  / `void_decision_id`. The sale's audit `data` gains the stock entry ids; stock entries made this
  way are covered by that audit entry, not a second one.
- **Rationale**: One transaction means a sale and its stock movement cannot diverge; the 003 retry
  path (`known()` / unique violation re-read) returns before any stock write, so retries do not
  double-count (SC-006).

## R7. Price-list kinds

- **Decision**: `kind` CHECK becomes `washer|dryer|product|service`; `other` goes away (edited in
  place — not deployed). `unit` (1–20 chars) is required for products and NULL otherwise;
  `low_stock` is an optional non-negative integer for products only. A trigger refuses a `kind`
  change (already: kind never changes). The product's opening entry is written in the same
  transaction as the item.
- **Rationale**: Matches the spec's four kinds; the existing "kind never changes" trigger already
  enforces AS2-3.

## R8. API shape and versioning

- **Decision**: Prefix `/api/attendant/v1`, routes in a new group in `src/routes/api.rs`; the owner
  routes move into a nested `owner_only` group so the attendant group is not wrapped by it. JSON
  only; errors use the existing `Refusal` codes (`{message, code, errors?}`), 401 for
  missing/ended sessions with `code` telling the app why (`idle`, `revoked`, `disabled`,
  `signed_out`). The app sends `X-Wattlark-App: <versionCode>`; a middleware answers `426
  app_outdated` below the server's minimum; responses carry `X-Wattlark-Api: 1`.
- **Rationale**: The framework's only versioning convention is the prefix; a header check covers
  FR-020 in both directions (the app refuses an unknown `X-Wattlark-Api`).

## R9. Attendants off the browser counter

- **Decision**: Web sign-in refuses attendant accounts with "Use the Wattlark app on the shop's
  phone." The counter, shift and sale web routes move into the owner-only group (owner keeps them).
  Existing 003 attendant web tests are rewritten to target the API.
- **Rationale**: FR-023 and the "app only" answer; refusing at sign-in is the single choke point.

## R10. Device on records

- **Decision**: Nullable `phone_id` on `sales`, `void_requests`, `shifts` (`opened_phone_id`,
  `closed_phone_id`) and `stock_entries`; set for app requests, NULL for the owner's browser.
  Audit data includes it.
- **Rationale**: FR-019 and AS7-7 without a separate join table.

## R11. Android stack details

- **Decision**:
  - Single `:app` module; Compose + Material 3; Navigation Compose; one ViewModel per screen with
    `StateFlow` UI state; coroutines for I/O; no DI framework (a small `AppContainer`).
  - Networking: OkHttp with a custom `X509TrustManager` that accepts only the pinned SPKI and a
    `HostnameVerifier` that accepts the enrolled host; Retrofit + kotlinx.serialization converter;
    timeouts 5 s connect / 10 s read; no automatic retry except the sale/stock submit, which reuses
    its `submit_key`.
  - Storage: DataStore (preferences) for host, port, pin and the device token ciphertext; the
    Keystore AES-256-GCM key is non-exportable. Session token only in memory.
  - Money: `Long` minor units; display with the shop currency from `GET /me`.
  - Accessibility: system font scaling, `contentDescription` on every icon, 48 dp minimum targets.
  - Versions: latest stable AGP, Kotlin, Compose BOM at implementation time, pinned in
    `libs.versions.toml`; JDK 17 toolchain (Android Studio's bundled JBR works).
- **Rationale**: The smallest stack that covers Keystore, pinning, camera scanning and Compose; no
  database because nothing is kept for later (FR-015).
- **Alternatives**: Hilt/Koin — unnecessary for ~8 screens; Ktor client — fine, but OkHttp's
  trust-manager hook is the most direct for SPKI pinning to a self-signed certificate.

## R12. Idle and sign-out for app sessions

- **Decision**: The guard ends a session (`ended_ms`, `end_reason = idle`) when `now −
  last_active_ms ≥ 900 000`; closing the shift, signing out, disabling the attendant, resetting
  their password, and revoking the device end sessions with the matching reason. The app returns to
  sign-in on any 401 and on 15 minutes without touch input (client-side timer mirrors the server).
- **Rationale**: Same limit and same events as 003 (`end_sessions`), extended to token sessions.

## R13. App visual direction (Spotify-inspired, own brand)

- **Decision**: Take Spotify's interaction patterns, not its brand. Dark theme by default, with a
  light theme that follows the system setting. Large, bold headings, near-black surfaces, and items
  shown as big tiles on a two-column grid. A row of kind chips (All, Wash, Dry, Products,
  Services) sits above the grid. A bottom bar has three tabs: Sell, Shift and Stock. While a sale
  has lines, a **sale bar** sits above the tabs, like a mini-player: it shows the line count, the
  total and a Pay button, and tapping it opens the full sale sheet. Each kind has its own tile
  colour. Primary buttons are pill-shaped. The accent is our own amber. The font is Inter, bundled
  in the app. Icons are Material Symbols, bundled as vector drawables. Tokens and components are in
  [contracts/app-ui.md](contracts/app-ui.md).
- **Rationale**: The attendant sells the same few items many times a shift. Tile grids and kind
  chips let them reach any item in one or two taps. The sale bar keeps the running total in view
  without leaving the grid, which supports SC-001's 8-tap budget. A dark theme cuts glare and
  battery use on an always-on counter phone. The light theme is there for bright shop corners.
  Everything is bundled because FR-020 forbids loading anything from the internet, which rules
  out downloadable Google Fonts. Every text/background pair meets WCAG AA contrast (FR-021); the
  ratios are listed in the contract.
- **Not taken**: Spotify's green (#1DB954), its Circular typeface, its logo and its icon set. These
  are its brand, and the app must not look like a Spotify product. Its horizontal "shelf"
  carousels are also out: they hide items off-screen and need swipes, which cost taps at a till.
- **Alternatives considered**: Stock Material 3 with dynamic colour, rejected because colours vary
  by phone wallpaper and contrast cannot be guaranteed. Matching the owner's shadcn browser look
  (starter kit), rejected because it is desktop-dense and light-only, wrong for one-handed counter
  use. A list-only sale screen, rejected because it needs more scrolling and gives worse targets
  than tiles.
