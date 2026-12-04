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
| no owner yet | every screen redirects to `/setup`; `/setup` answers loopback only | — |
| a poller fails | restarted on the next recorder tick; the gap is recorded | — |
| SIGTERM/SIGINT | pollers stop, work in progress gets `SERVER_SHUTDOWN_TIMEOUT` (20 s), lock released | 0 |

## `wattlark:import {source}`

Copies an old server's database file into this server's database, which must hold no shop data
yet (data model: Migration run). `WATTLARK_KEY` must be the old server's master key.

| Situation | Output | Exit |
|-----------|--------|------|
| success | per-table counts, chain lengths, report path | 0 |
| source lock held (`<dir>/wattlark.lock`) | `stop the old server first` | 2 |
| source chain broken | `audit chain breaks at seq N`; nothing written | 3 |
| this server's database already holds shop data | `target exists; … nothing is copied over it` | 4 |
| free space < 2 × source size | needed and free MB | 5 |
| a stored password cannot be decrypted with `WATTLARK_KEY` | `master key does not match`; nothing written | 6 |
| any count/checksum/chain mismatch after copy | the table or seq; temp copy removed | 7 |

## `wattlark:parity [--specs=specs] [--tests=tests]`

Prints every acceptance ID of specs 001, 005 and 007 (007's under their 006 names) with the
non-ignored test functions under `--tests` named after it, or the owner gate that stands in for a
test (`OWNER_GATES` in `src/support/parity.rs`, each with its reason). Exits 0 only when no ID is
missing; otherwise it exits 1 and lists the missing IDs. It reads names and does not run the
tests: `tests/parity.rs` runs the same check inside `cargo test`, so the suite passing is the
"passing" half. No report file is written; the owner's Decisions stay in
`specs/006-laravel-rewrite/parity.md`.

## `wattlark:bench-compare --device= [--hours=1]`

Compares, for one device, the last `--hours` recorded by the Rust server (rows written before the
first `server_runs` row of the new server) with the first `--hours` recorded by the new server.
Prints the seconds with a reading in each, and every missing second of the new run that falls
outside a recorded gap. Exits 0 when the new count is at least the Rust count and no missing
second is unexplained (US1-AS2); otherwise exits 1.
