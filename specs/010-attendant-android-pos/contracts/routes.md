# Contract: Owner routes and role changes

Additions and moves in `src/routes/web.rs` and `src/routes/api.rs`. The 005/003 conventions hold:
Inertia visits, CSRF on forms, `303` after a write, field errors via the error bag (`Refusal`),
`no-store`, CSP, writes under `audit_ok`.

## Middleware groups after this feature

```text
web: setup_done, Authenticate, enabled_only
└── owner_only ........ every 005/003/004 owner screen, the browser counter (moved here),
                         and the new screens below (writes also under audit_ok)
api /api/...  ......... owner_only (unchanged owner API, now a nested group)
api /api/attendant/v1 . app_version, then:
    ├── (none) ........ POST /enrolments, POST /sessions (throttled)
    └── Authenticate::via::<AttendantTokens>() ... everything else (writes under audit_ok)
```

- Web sign-in (`sessions::store`) refuses attendant accounts with "Use the Wattlark app on the
  shop's device." (AS7-6, FR-023). `attendant_idle` is no longer needed on web routes; its logic
  moves into the token guard.
- `actions::attendants::end_sessions` (disable, password reset) also ends the attendant's
  `phone_sessions` with the matching reason.

## New owner screens

| Method | Path | Handler | Input | Success | Notes |
|---|---|---|---|---|---|
| GET | `/shops/{shop}/phones` | `phones::index` | — | `Phones` page | enrolled devices (name, enrolled, last seen, app version, revoked), TLS fingerprint |
| POST | `/shops/{shop}/phones/enrolments` | `phone_enrolments::store` | `phone_name` | 303 back, flash carries the one-time code + QR SVG + expiry | shown once; a name in use is refused under `phone_name`; AS7-1 |
| DELETE | `/phones/{phone}` | `phones::destroy` | — | 303 | revoke: sets revoke pair, ends its sessions; confirmation dialog (principle 5) |
| GET | `/shops/{shop}/stock` | `stock::index` | `?from&to` | `Stock/Index` page | per product: on hand, low, below zero, last count; range totals of missing/surplus with value (AS6-1, AS6-3) |
| GET | `/items/{catalogue_item}/stock` | `stock::show` | `?from&to` | `Stock/Show` page | opening, per-type totals, closing, entry list (AS6-2) |
| POST | `/shops/{shop}/stock-entries` | `stock_entries::store` | as API `POST /stock-entries` | 303 | owner stock in / write-off / count from the browser |
| POST | `/stock-entries/{stock_entry}/reversal` | `stock_entry_reversals::store` | `note` | 303 | owner only (AS4-3, FR-010) |

## Changed owner screens

- `Catalogue`: kind select (washing, drying, service, product, in that order); product fields unit,
  opening units (create only), low-stock level; kind read-only after the first sale or stock entry.
- `Shifts/Show`, sale detail: show the device each sale, void request and shift action came from.
- Status / home: badge counts for products low or below zero next to pending voids.

> **Added by 014**: the owner's pages and writes of the queue:
> [014's web contract](../../014-laundry-queue/contracts/owner-web.md).

## Removed for attendants

- `GET /counter`, `POST /shifts`, `POST /shifts/{shift}/sales`, `POST /shifts/{shift}/closing`,
  `POST /sales/{sale}/void-requests` on the web: owner only from now on.
