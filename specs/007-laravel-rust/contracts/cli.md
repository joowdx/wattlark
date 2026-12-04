# CLI Contract

All commands run as `wattlark <command>` from the release binary, or as
`cargo run -- <command>` in development. Environment: `WATTLARK_DB` (default `data/wattlark.db`),
`WATTLARK_BIND` (default `0.0.0.0:8720`), `WATTLARK_KEY` (default `data/master.key`),
`LOG_LEVEL` (default `info`).

## `wattlark:serve`

Runs the server, in the Rust start order:
1. Lock.
2. Key.
3. Database and migrate.
4. Audit verify.
5. Owner count.
6. Clock recovery.
7. Heartbeat.
8. Writer.
9. Retention.
10. Storage watch.
11. Pollers.
12. Web child.

| Situation | Behaviour | Exit |
|-----------|-----------|------|
| lock held | stderr `wattlark-server: another wattlark server is using {dir} (lock {path} is held); only one server may poll the plugs` | 1 |
| key file has group/other bits | stderr names the file and the required mode 0600 | 1 |
| `WATTLARK_BIND` not `host:port` | stderr names the value | 1 |
| no owner yet | web child on `127.0.0.1:<port>` only | — |
| owner appears | web child restarted on `WATTLARK_BIND` (+ loopback if specific address) | — |
| web child exits | restarted after 1 s; logged | — |
| SIGTERM/SIGINT | stop pollers, flush writer, close child, release lock | 0 |
| memory > 512 MB or uptime > 7 d | same as SIGTERM, logged as planned restart | 0 |

## `wattlark:import {source} [--target=]`

Copies a Rust-server database into the new server's store (data model: Migration run).

| Situation | Output | Exit |
|-----------|--------|------|
| success | per-table counts, chain lengths, report path | 0 |
| source lock held (`<dir>/wattlark.lock`) | `stop the old server first` | 2 |
| source chain broken | `audit chain breaks at seq N`; nothing written | 3 |
| target exists | `target exists; pass --target= or move it` | 4 |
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
