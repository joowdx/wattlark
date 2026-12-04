# Research: Laravel for Rust Rewrite

Spike run 2026-12-04 on `laravel-rust` 0.2.0 (crates.io, MIT, Rust ≥ 1.99; local toolchain
1.100.1). Skeleton: `github.com/laravel/rust` at 46f2828. Framework docs are bundled in the crate
(`<cargo registry>/laravel-rust-0.2.0/docs/`, found with
`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) and are the source for every
answer below.

## R1 Scaffold without the installer script

- **Decision**: start from a copy of the `laravel/rust` skeleton, not `laravel new`. Run app
  commands with `cargo run -- <command>`, as the skeleton's `AGENTS.md` allows when the CLI is
  absent.
- **Rationale**: the CLI installer (`laravel.com/install.sh`, a cargo-dist script fetching
  `laravel/cli-releases` v0.5.0) was refused by the session's permission check. The skeleton is
  what `laravel new --rust` produces.
- **Alternative**: the owner installs the CLI themselves; it only adds convenience (`laravel
  make:*`, `laravel dev`).

## R2 Database: SQLite

- **Decision**: feature `database-sqlite`, `DB_CONNECTION=sqlite`,
  `DATABASE_URL=sqlite://data/wattlark.db?mode=rwc&journal_mode=wal&synchronous=normal`.
- **Verified**: with `refresh_database()` the skeleton's migrations ran on SQLite and each test's
  writes rolled back (spike tests `sqlite_refresh_database_migrates`,
  `sqlite_rolls_back_between_tests`, both passing).
- Migrations are Rust files with `pub async fn migrate(tx: &mut AnyTransaction<'_>)`. They use the
  schema builder, with raw SQL through `db::query!(…).unprepared()` for the append-only and
  hash-chain triggers (docs: migrations.md, database.md). They are compiled into the binary.

## R3 Recorder: one poller per plug

- **Decision**: a `Recorder` singleton service (`src/services/recorder.rs`), plus a tick in
  `src/app.rs`: `ticks.every(1.seconds(), recorder::reconcile).immediately().when(|h|
  h.is_server())`.
  - `reconcile` starts a `task::background` loop for each enabled plug that has none, and stops
    the loops of plugs that are disabled or gone.
  - The map keyed by plug id makes "one poller per plug" structural.
  - A lock file in `storage/` refuses a second server process (FR-011).
- **Rationale**: ticks never overlap and run only in `serve` (docs: tasks.md). Background tasks
  are awaited on graceful shutdown.
- **Alternative rejected**: polling every plug inside one tick. One slow plug would delay the
  others.

## R4 Live status feed

- **Decision**: server-sent events through `laravel::http::sse::EventStream` at
  `GET /shops/{shop}/live`.
  - A `LiveFeed` singleton holds a `tokio::sync::broadcast` channel. The recorder publishes
    `ReadingRecorded` and `GapOpened` into it.
  - The existing `resources/js/hooks/useLiveShop.ts` keeps using `EventSource`.
- **Rationale**: SSE is built in (docs: responses.md, Event streams), with no Reverb process. It
  works offline on the LAN.

## R5 Contracts and the container (SOLID: D, O, L, I)

- Trait contracts are registered with `app.singleton_as(…) as Arc<dyn Trait>`, injected with
  `Inject<dyn Trait>` and swapped in tests with `swap_as` (docs: container.md). Async methods
  need `async-trait`.
- Contracts exist only where a second real implementation exists:
  - `PlugDriver`: TP-Link and the fake.
  - `Transport`: KLAP and TPAP.
  - `NetworkScanner`: the LAN scanner and the fake.

  The vendor password box (`SecretBox`) has a single implementation and stays a concrete
  service.
- **Time**: a small `Clock` contract (`wall_ms`, `mono_ms`, `boot_ms`, `sleep_until`) with
  `SystemClock` and the test `ManualClock`. `laravel::now()` cannot tell host sleep from a wall
  clock jump, and the recorder tests step time a second at a time without waiting.

## R6 HTTP, validation, auth

- Handlers are resource modules with CRUD verbs. Non-CRUD operations become sub-resources, for
  example `plug_enablements::{store,destroy}` and `account_passwords::update` (skeleton
  `AGENTS.md`, writing skill §3).
- Validation and authorisation live in `#[laravel::input]` structs with `#[validate(...)]`, which
  must declare `anyone`, `authenticated` or `authorize`. A failed browser form gets a redirect
  back with errors; the API gets 422 (docs: validation.md).
- Auth: session guard `auth.session::<model::Users<User>>()` with bcrypt (docs:
  authentication.md, hashing.md). Login throttling uses the rate limiter (docs: rate-limiting.md).
- CSRF: `PreventRequestForgery` in the `web` group checks `Sec-Fetch-Site` first and falls back
  to the session token. Plain-HTTP LAN browsers send no `Sec-Fetch-Site`, so every form and
  Inertia request carries the token (docs: csrf.md).
- Headers: the framework adds `X-Frame-Options` and `nosniff`. The CSP and the remaining headers
  come from `src/http/middleware/security_headers.rs`.

Differences from the 001 compat notes, all framework conventions kept on purpose: request strings are
trimmed and an empty field counts as absent (so `" owner"` sets up `owner`, and an empty scan `target`
scans the whole LAN); the session cookie is the framework's encrypted `wattlark_session`, not
`wl_session=<64 hex>`, still `HttpOnly; SameSite=Strict`; sessions live in the framework's store.

## R7 Packaging

- `cargo build --release` produces one binary with the migrations built in. Next to it go
  `public/` (the Vite build), `resources/views/` and `storage/` (docs: deployment.md). Node is not
  needed at runtime when SSR is off.
- The shop package is a folder (binary, `public/`, `resources/views/`, `storage/`, `.env`) plus a
  launchd or systemd unit. Embedding the assets in the binary is not offered by the framework and
  is not needed.

## R8 Tests

- `#[laravel::test] async fn …(app: Application)` with `app.get/post`, the assertion helpers,
  `acting_as`, fakes, `swap_as` and `travel` (docs: testing.md).
- Browser tests are Rust integration tests in `tests/browser_*.rs` using `chromiumoxide`, as the
  reference `wattlark-browser-tests` did, against a server started in the test. The axe checks
  inject `axe-core`, an npm dev dependency.
- Test names keep the acceptance IDs (`usN_asM_…`, `asN_M_…`, `scNNN_…`, `f005_…`, `f006_…`) so
  the parity check maps them.
