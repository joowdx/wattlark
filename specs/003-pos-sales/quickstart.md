# Quickstart: POS Sales with Attendant Logins

## Automated checks

```bash
cargo test --workspace --all-features
```

```bash
cargo test -p wattlark-browser-tests
```

The browser tests need Google Chrome installed.

What they cover:
- Every acceptance ID AS1-1 … AS5-5 (`tests/pos_us*.rs`).
- The migration of a 001-era database (`tests/migration_0002.rs`).
- Append-only triggers (`tests/pos_append_only.rs`).
- The attendant route sweep and password leak checks (`tests/pos_security.rs`).
- The counter at 360 px with axe, double tap and keyboard (`counter.rs`).

## By hand (no plug needed)

1. Start with a copy of an existing database so the migration is exercised:

   ```bash
   cp data/ui-trial.db data/pos-trial.db
   ```

   ```bash
   WATTLARK_DB=data/pos-trial.db cargo run -p wattlark-server
   ```

   Then open the system page and run Verify. Expected: the history verifies, and the earlier
   entries are still listed.
2. As the owner, add the price list:
   - Wash ₱60 (washer service), Dry ₱60 (dryer service), Detergent ₱15 (other).
   - Make sure the shop has Washer 1 and Dryer 1.
3. Attendants → add `ana` with a password typed twice. Expected: the password is not shown
   anywhere.
4. On a phone on the shop Wi-Fi, open `http://<server-ip>:8720/` and sign in as `ana`.
   Expected: the counter, with no owner menu.
5. Open a shift with a float of 500.
6. Record each of these and time one of them (SC-001: under 20 s):
   - Wash on Washer 1 and Detergent ×2, cash. Expected total: ₱90.00.
   - Dry on Dryer 1, GCash with a reference.
   - Wash on Washer 1, cash.
7. Request a void of the last wash with the reason "wrong machine". Expected: the sale shows
   "void pending".
8. As the owner (desktop), check the "Voids (1)" badge and approve the request. Expected: the
   attendant's counter shows the sale as voided after a reload.
9. As `ana`, open an owner URL such as `/shops/1/machines`. Expected: "Not available for
   attendant accounts".
10. Close the shift with a count of 590. Expected:
    - Expected cash ₱590.00 (500 + 90), difference ₱0.00, GCash ₱60.00.
    - The phone is signed out.
11. As the owner, open Shifts and filter by `ana` and today. Expected: one shift, and the totals
    match step 10.
12. Change Wash to ₱70. Expected: the old shift still shows ₱60. A new shift's sale uses ₱70.

## Reset

`data/pos-trial.db` is a scratch copy: delete it when done. `data/` is never committed.
