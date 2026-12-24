# Contract: Routes

Additions to `src/routes/web.rs`, all inside the existing `owner_only` group (003 SC-004): an
attendant gets `403`, the same `Error` page as the other owner screens. Every route is a `GET`;
nothing is written, so no CSRF form, no `audit_ok` gate and no audit entry. `no-store` and the
CSP hold as on every page.

| Method | Path | Handler | Input | Success | Refusals |
|---|---|---|---|---|---|
| GET | `/shops/{shop}/reconciliations` | `reconciliations::index` | query `attendant?`, `from?`, `to?` (shop-local dates) | `Reconciliation/Index` page for the range; with no query at all, today; one blank end is open, as on the Shifts page | bad dates or `from > to` → field errors, as on the Shifts page (`requests::days::local_days`) |
| GET | `/shifts/{shift}/reconciliation` | `shift_reconciliations::show` | — | `Reconciliation/Index` page for that one shift | `404` for a shift of another shop |
| GET | `/machines/{machine}/reconciliation` | `machine_reconciliations::show` | query `shift?` or `from?`, `to?` | `Reconciliation/Machine` page (timeline) | `404` for a machine or shift of another shop; bad dates as above; `shift` with `from`/`to` → field error on `shift` |

- The machine page keeps the period of the page it was opened from: the Index rows link with the
  same `shift` or `from`/`to` query.
- A retired (inactive) machine still has its page; it appears on Index only for periods in which
  it has a sale, a cycle or an assignment.
- **Changed by 014**: sold washes and dries are counted for the machine their order was put in and in the shift
  when it was put in, no longer for a machine named at the sale.
- Links in from existing pages: `Shifts/Show` gets "Check against the machines" →
  `/shifts/{shift}/reconciliation`; `SalesNav` gets a fifth entry, "Machines", →
  `/shops/{shop}/reconciliations`.

Every path above is also listed in `resources/js/lib/routes.ts` (`tests/f005_routes.rs` compares
the two).
