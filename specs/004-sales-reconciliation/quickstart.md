# Quickstart: Sales reconciliation (004)

How to prove 004 works. Design: [data model](data-model.md), [routes](contracts/routes.md),
[props](contracts/ui-props.md), [decisions](research.md).

## Prerequisites

003 is in place (shifts, sales, voids) and the tree is clean:

```bash
cargo test && npm run types && npm run build
```

## Automated checks

| What | Command | Proves |
|---|---|---|
| Pure reconciliation, generated cases | `cargo test f004_sc001` | SC-001: sold, counted and verdict equal an independent count |
| Unknown is never certain | `cargo test f004_sc002` | SC-002, AS2-1..AS2-7 |
| One shift | `cargo test f004_as1` | AS1-1..AS1-7 |
| Days, attendant, no shift open | `cargo test f004_as3` | AS3-1..AS3-5 |
| Machine timeline | `cargo test f004_as4` | AS4-1..AS4-4 |
| Attendants refused | `cargo test f004_as1_8 f004_sc004` | AS1-8, SC-004 (owner-route sweep) |
| 200 sales, 10 machines | `cargo test f004_sc005` | SC-005, under 2 s |
| Browser: 360 px, axe, no foreign hosts | `cargo test --test browser browser_reconciliation` | AS4-5, SC-006 (needs `npm run build`) |
| Every 004 ID has a test or a gate | `cargo test parity` | 004 is scanned; SC-003 is the only owner gate |
| Lint and types | `cargo clippy --all-targets && cargo fmt --check && npm run types && npm run lint && npm run format:check && npm test` | clean |

## By hand (preview pane, "wattlark" launch config)

1. Start the app, sign in as the owner, and use a shop with one washer and one dryer, each with
   a plug, plus an attendant and the price list (003 quickstart, section 3).
2. Sales → Machines. Today's rows appear with the "Still running" note while a shift is open.
3. Close a shift with one more wash sold than counted. Open the shift from Sales → Shifts and
   choose "Check against the machines": the washer reads "1 more sold than counted".
4. Switch a plug off for part of a shift: that machine reads "at least" and "Cannot be checked",
   and the stretch is listed with "Switched off".
5. Open a machine row: sales, cycles and the stretch appear in time order, with no line joining a
   sale to a cycle.
6. Pick 1–2 December and filter by an attendant; the totals change to that attendant's shifts.
7. Repeat 2–5 at 360 px (mobile preset), then reset the viewport.
8. Sign in as an attendant and open `/shops/{shop}/reconciliations`: "Not available for attendant
   accounts".

Owner gate (not automated): SC-003, finding the shift and machine of a possible unpaid run from
the sidebar in under 30 seconds on a phone.
