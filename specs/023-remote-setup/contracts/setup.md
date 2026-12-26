# Contract: Setup

Replaces the setup rows of 001 `http-api.md`, 005 `ui-routes.md` and 007 `compat.md` §5, `ui-pages.md` and `cli.md`.

## Server output

`serve`, when no user exists, writes this once to standard error before it accepts connections:

```text

  SETUP CODE: 7K3M-Q2XD

  This server has no owner yet. Open http://<its IP address>:8720/ in a browser on any machine of
  the shop's network and enter this code on the setup page. Each start makes a new code; only the newest one works.

```

The port is the one the server listens on. `<its IP address>` is printed as it stands here: a machine can have several, and the server
does not guess. With an owner, or for any other command, nothing is written.

## Page

| Method | Path | Answer |
|---|---|---|
| GET | `/setup` | no owner: page `Setup`, no props, the same for every machine. Owner: redirect to `/login` |
| POST | `/setup` | `{setup_code, username, password, password_confirmation}` → owner made, signed in, redirect to `/` |

Fields in this order: **Setup code**, **Username**, **Password**, **Password again**. Hint under the code: "The server shows it
in its output when it starts. Read it over SSH." The code stays in the form after a refusal; the passwords are emptied.

| Refusal | Where | Text |
|---|---|---|
| field rule | under the field | as before |
| `bad_setup_code` | under Setup code | "This code is wrong. The newest one is in the server's output." |
| `rate_limited` | above the form | "Too many attempts — wait a minute and try again." |
| `audit_broken` | above the form | as before |
| `already_set_up` | above the form of the sign-in page | "The owner is already set up. Sign in instead." |

## API

`POST /api/setup` `{setup_code, username, password}` → `201 {user}` and the session cookie, from any machine.

| Order | Status | `error` | When |
|---|---|---|---|
| 1 | 503 | `audit_broken` | the change history failed verification |
| 2 | 400 | `invalid` | a field breaks a rule |
| 3 | 409 | `already_set_up` | a user exists, whatever the code |
| 4 | 429 | `rate_limited` | 5 wrong codes from this address within a minute, whatever the code |
| 5 | 403 | `bad_setup_code`, field `setup_code` | the code is missing or wrong |
| 6 | 409 | `already_set_up` | another request made the owner in the meantime |

`403 not_local` no longer exists.

The page has the same order with one difference: `already_set_up` (3) comes before the field rules (2), because the route itself is closed
once an owner exists.
