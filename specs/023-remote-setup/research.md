# Research: First-Time Setup from Another Machine

Checked in the code of `master` and in the documents of laravel-rust 0.2.0.

## R1. Where the code lives

**Decision**: a container service, `SetupCode`, that keeps the hash of the current code in memory. Empty by default; while it is
empty no code is right. The `booted` hook in `src/app.rs` fills it for `serve`, when there is no user.

**Rationale**: the code must stop working when the server stops and change at each start (FR-004): memory does both by itself.
`booted` already does the work that only a server does, after the instance lock, so a second server never makes a code. The hash means
that nothing can show the code after it is printed.

**Alternatives considered**: a table row, as for tablet enrolment (needs cleaning up, ends up in backups); a file in the data folder
(a second place to protect); a code derived from the app key (the same after a restart).

## R2. The code itself

**Decision**: 8 characters shown as `XXXX-XXXX`, from the alphabet of tablet enrolment (no I, L, O or U). Making and normalising
move from `actions/enrolments.rs` to `support/typed_code.rs`, and both use them. Compared as hashes.

**Rationale**: 40 bits. At 5 wrong codes a minute, 250 machines guessing for a year have a chance of about 1 in 1,700, and the code changes
at each start. The person already meets the same kind of code when enrolling a tablet. Small letters, spaces and dashes are accepted,
and O, I and L read as 0 and 1. Comparing hashes gives nothing away through timing.

**Alternatives considered**: 6 digits (too few with many machines guessing); a long token or a link with the code in it (hard to copy by
hand, and a link ends up in browser history).

## R3. Showing it

**Decision**: written straight to standard error, not through `tracing`. The text is in [contracts/setup.md](contracts/setup.md).

**Rationale**: a log record disappears with `LOG_LEVEL=warn` or `off`, becomes JSON with `LOG_FORMAT=json`, and is copied to files
by the `daily` channel. Standard error always reaches the terminal, `docker compose logs`, `journalctl -u wattlark` and the file launchd writes, beside the log. Older
starts can still be there, so the text and the form say that the newest code counts.

**Alternatives considered**: `tracing::info!` (above); `tracing::error!` (still JSON or off, and not an error); a command that shows the
code (it would run in another process, which does not have it).

## R4. The code is kept nowhere else

**Decision**: the field is called `setup_code` and is added to `errors.dont_flash`. The value is not logged and not in the history entry.

**Rationale**: after a refused form the framework stores what was typed in the session, which is a database row; it leaves out only the
password fields by itself. The browser keeps the typed code in the form, so the owner does not type it again (AS1-3).

**Alternatives considered**: the name `code`, which other forms use for things that may be kept.

## R5. Order of the checks

**Decision**: `503 audit_broken` → `400` field rules → `409 already_set_up` → `429 rate_limited` → `403 bad_setup_code` → hash the
password → `409 already_set_up` again, inside the transaction. On the page `setup_pending` (R7) runs before the field rules, so there the first
`409` comes before the `400`. The action `setup::complete` holds everything after the field rules, for
the page and the API.

**Rationale**: field rules before the code cost nothing in safety, since they say nothing about it, and AS1-3 needs them. The owner check
comes before the code, so that whoever loses the race learns that the server is set up and not that the code is wrong (AS3-3). The
code comes before the hash, which is slow on purpose. The check inside the transaction is the one that guarantees one owner (SC-002). A
missing code counts as a wrong one (AS2-2).

The code is not erased when the owner is made: from that moment the owner check refuses every request. Erasing it would let a request
that is between the two checks be told "wrong code".

**Alternatives considered**: the code first (tells the loser the wrong thing); a rule in the request struct (it would need the
service and the throttle there, and the API and page would answer `400`).

## R6. The throttle

**Decision**: `Limit::per_minute(5)` with the key `setup:{ip}`, shared by page and API, hit only by a wrong code, checked before
the code: the pattern of `actions/logins.rs`. The conversion of its `429` into a refusal moves next to `Refusal`, since two
handlers need it.

**Rationale**: FR-010 asks for the same as sign-in. The address is reliable: only this machine may set `X-Forwarded-For`.

## R7. A form sent after someone else finished

**Decision**: `setup_pending` still redirects `GET /setup` to sign-in; for a `POST` it refuses with `already_set_up`. `web_errors`
sends that one refusal to the sign-in page instead of back, with its message, which `Login` already shows through `FormError`.

**Rationale**: today the POST is redirected without a word, and AS3-3 wants the person to learn why. "Back" leads to `/setup`, which redirects again, and
the message is lost on the way.

## R8. What other machines reach before there is an owner

**Decision**: nothing new is closed. A test asks for every registered route from another address and expects setup, sign-in required, or a refusal.

**Rationale**: owner screens redirect to `/setup` (`setup_done`), the API and the tablets' API need a session or token, the enrolment
codes need an owner, and the TLS port opens only with an owner. `/up` and `/api/health` answer, with no shop data (plan, Complexity
Tracking). `POST /api/logout` answers an empty `204`, since nobody is signed in. `loopback_only` guards only the two setup routes, so it is deleted.

An address typed as a name is refused by `shop_hosts` unless it is the host of `APP_URL`; README therefore tells the person to use
the IP address, and so do the printed text and the spec.

## R9. Documents to correct

**Decision**: change what is in force, leave what records the past (`tasks.md`, `research.md` and the plans of finished features).

| File | Change |
|---|---|
| `specs/001-metering-core/spec.md` FR-028; `contracts/http-api.md` setup row; `quickstart.md` section 1 | any machine, with the code |
| `specs/005-owner-admin-ui/spec.md` US1 text, AS1-1, AS1-2, FR-002, FR-020; `contracts/ui-routes.md`; `quickstart.md` | the same form everywhere |
| `specs/007-laravel-rust/spec.md` FR-006; `contracts/compat.md` §5 and §6; `contracts/ui-pages.md`; `contracts/cli.md`; `test-map.md` | the new order, field and output |
| `PRODUCT.md`, "First run" | from any machine, with the code |
| `README.md` "Docker" and "Using the screens"; `compose.yaml`; `.env.example`; comments in `build/systemd` and `build/launchd` | how to read the code |

005 AS1-2 keeps its number with a new meaning ("another machine gets the same form"), so its test is rewritten and `tests/parity.rs`
stays complete.

## R10. Tests that need another proof

**Decision**: `f010_tls::the_app_sees_the_phone_not_the_front` uses `not_local` to prove that the app sees the tablet's own address. It
will use the throttle: five wrong codes through the front from the LAN address, then `429` there and `403` from loopback.
The test sends username `x` and password `y` today; it must send fields that pass the rules, or the code is never looked at.

`tests/f001_api_common` swaps in a `SetupCode` that the tests know. `create_owner` stays public for the many tests that only need an
owner; the handlers call `complete`.
