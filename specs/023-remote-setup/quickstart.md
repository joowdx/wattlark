# Quickstart: First-Time Setup from Another Machine

What is expected in detail: [contracts/setup.md](contracts/setup.md).

## Automated checks

```bash
cargo test f023
cargo test parity
npm run build && cargo test --test browser browser_setup
```

All pass. `f023_setup_code_output` starts the real program in a folder of its own.

## By hand, on one computer

1. Start with an empty data folder, on free ports (never 8720, 8721 or 8730):

   ```bash
   D=$(mktemp -d) && export DATABASE_URL="sqlite://$D/w.db?mode=rwc" WATTLARK_DATA="$D" WATTLARK_KEY="$D/master.key" WATTLARK_LOCK="$D/w.lock" WATTLARK_TLS_PORT=8751 && cargo run -- migrate --force && cargo run -- serve --port 8750
   ```

   The output shows `SETUP CODE:` and what it is for (AS2-1).
2. Stop it and start it again: another code (AS2-4).
3. On a phone on the same network, open `http://<this computer's IP address>:8750/`. The setup form is there, code field first (AS1-1).
4. Send it with the old code: "This code is wrong…" (AS2-2). Send it with different passwords and the new code: the passwords are
   corrected, the code is still filled in (AS1-3).
5. Send it with the new code in small letters: signed in (AS1-2).
6. Open `/setup` on the computer: the sign-in page (AS3-1). Start the server again: no code (AS2-6).

**Result, 2027-01-02, 0.4.1, the shop's tablet (Android 17) as the other device**: all six steps as expected.

- 3: over the network address the server gave the tablet the setup page. Its browser did not open that address: it first asks
  Android's "find, connect to … nearby devices", which was left for the owner to answer.
- 4 and 5, and the form itself, were therefore done in the tablet's browser at `localhost:8750`, passed on to the computer over adb.
  The old code: "This code is wrong. The newest one is in the server's output." Different passwords: the code and the username
  stayed. The new code in small letters: signed in, at "Add your first shop".
- 6: `/setup` leads to the sign-in page, and the next start printed no code.

## The owner's check (SC-001)

On the mini PC, over SSH, with nothing set up yet:

```bash
docker compose up -d && docker compose logs wattlark
```

Then make the owner account from a laptop. It takes under 2 minutes, counted from the running server, with no tunnel and no setting changed.

## Documents (SC-005)

```bash
git grep -n -i "not_local\|loopback\|server machine\|localhost.only\|localhost:8720/api/setup\|only from the machine\|listens only on" -- . ':!specs/*/tasks.md' ':!specs/*/research.md' ':!specs/*/plan.md' ':!specs/*/mockups' ':!specs/006*' ':!specs/023*'
```

Read each line it still finds: none may limit setup, or the server before an owner exists, to its own machine. The rest is about other things
(the TLS front, tests on loopback, the machine the server runs on).
