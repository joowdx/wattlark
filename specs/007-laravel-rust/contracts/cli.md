# CLI Contract

All commands run as `wattlark <command>` from the release binary, or as
`cargo run -- <command>` in development. Environment (`.env.example`): `DATABASE_URL` (default
`data/wattlark.db`), `SERVER_HOST`/`SERVER_PORT` (`0.0.0.0:8720`), `WATTLARK_DATA` (`data`),
`WATTLARK_KEY` (`data/master.key`), `WATTLARK_LOCK` (`data/wattlark.lock`),
`WATTLARK_TRANSPORTS` (`tpap,klap`), `LOG_LEVEL` (`info`).

## `serve [--host=] [--port=]`

The framework's server. Run `migrate` first. Before it binds, the app takes the instance lock and
loads the master key (creating it, mode 0600, on first start). While it serves, ticks run the
recorder (every second: one poller per enabled plug), retention and the storage check.

| Situation | Behaviour | Exit |
|-----------|-----------|------|
| lock held | stderr `another wattlark server holds {path}; only one server may poll the plugs` | 1 |
| key file has group/other bits | stderr names the file, its mode and the required 0600 | 1 |
| no owner yet | stderr shows a new one-time setup code before it accepts connections ([023 setup](../../023-remote-setup/contracts/setup.md)), whatever `LOG_LEVEL` is; every screen redirects to `/setup`, which answers every machine and needs the code | — |
| a poller fails | restarted on the next recorder tick; the gap is recorded | — |
| SIGTERM/SIGINT | pollers stop, work in progress gets `SERVER_SHUTDOWN_TIMEOUT` (20 s), lock released | 0 |

## `wattlark:parity [--specs=specs] [--tests=tests]`

Prints every acceptance ID of specs 001, 005 and 007 (007's under their 006 names) with the
non-ignored test functions under `--tests` named after it, or the owner gate that stands in for a
test (`OWNER_GATES` in `src/support/parity.rs`, each with its reason). Exits 0 only when no ID is
missing; otherwise it exits 1 and lists the missing IDs. It reads names and does not run the
tests: `tests/parity.rs` runs the same check inside `cargo test`, so the suite passing is the
"passing" half. No report file is written; the owner's Decisions stay in
`specs/006-laravel-rewrite/parity.md`.

