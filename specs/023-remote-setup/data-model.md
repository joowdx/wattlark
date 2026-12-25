# Data Model: First-Time Setup from Another Machine

No table and no column changes.

## Setup code (memory only)

| Part | Rule |
|---|---|
| Value | 8 characters of `0123456789ABCDEFGHJKMNPQRSTVWXYZ`, random, shown as `XXXX-XXXX` |
| Kept | its SHA-256 hash, in the server's memory; the value itself only until it is printed |
| Typed value | upper-cased, everything but letters and digits dropped, `O` → `0`, `I` and `L` → `1`, then hashed and compared |

**States**

| From | Event | To |
|---|---|---|
| none | `serve` starts and no user exists | current |
| none | `serve` starts and a user exists; any other command | none (every code is wrong) |
| current | the owner account is made | useless: every request is refused before the code is looked at |
| current | the server stops | none; the next start makes another |

## Owner account

As before: the first `users` row, role `owner`, made with its history entry in one transaction that first checks that no user exists.
The entry's data stays `{username, role, password: "<set>"}`.

## Wrong codes

Counted by the framework's rate limiter under `setup:{address}`: 5 in a minute. Right codes and refused fields do not count.
