# Data Model: Owner Admin UI

No new tables or migrations. The UI reads and writes only through the 001 API (see
[001 data-model](../001-metering-core/data-model.md) and
[http-api](../001-metering-core/contracts/http-api.md)).

## In-memory addition

| Where | Field | Type | Rule |
|---|---|---|---|
| `AppInner` | `storage` | `RwLock<Option<retention::Storage>>` | Set by every `retention::check` run. `None` until the first check. Read by the page layout for the low-storage banner (research R8). |

## View models (template inputs, not stored)

| View | Built from | Notes |
|---|---|---|
| `Layout` | `/api/me`, `/api/shops`, `AppInner.storage`, `AppInner.audit_ok` | Shop switcher, sign-out, banners for storage low and a broken history. |
| `StatusRow` | `/api/shops/{id}/status` entry | `state` and `gap_cause` are mapped through `labels.rs`. Carries `data-device`, `data-machine`, `data-ts` for `ui.js`. Unassigned plugs are grouped separately (AS2-4). |
| `MachineRow` | `/api/shops/{id}/machines` + `/devices` | Plug select lists every plug with its current machine (R11). |
| `AccountRow` | `/api/shops/{id}/accounts` | Login, vendor, status label, password-set time. Has no password field at all, so a template cannot render one. |
| `FoundRow` | `POST /api/shops/{id}/scan` response | Model, MAC, IP, registered machine or a register form with hidden `mac`, `ip`, `driver`, `account_id`. |
| `EventRow` | `/api/events` | Kind and cause labels, start/end in shop zone, duration, detail. `next_before_id` = last row's id when the page is full. |
| `EventFilter` | query string | `machine_id?`, `kind?`, `cause?`, `from` and `to` as dates in the shop zone, `before_id?`. Round-trips in the URL (AS4-2). |
| `FormState<T>` | the submitted form + API error | Field values to re-render (passwords excluded), `fields` errors, alert message. |

## Validation done in the UI (on top of, never instead of, the API)

- Single-IP scan target: must parse as IPv4 before calling the API, so the error sits beside the
  field. The API checks it again.
- Password and confirmation on setup must match. This is a UI-only check because the API takes
  one password.
- Dates in the events filter: `from ≤ to`.
- `next` on sign-in: a local path only (research R7).
