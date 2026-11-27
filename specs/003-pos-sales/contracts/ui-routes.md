# Contract: POS Screens (003)

These are additions to the 005 page router. The 005 conventions apply: urlencoded POST, 303
post-redirect-get, 4xx re-render with field errors, the CSRF guard, `no-store` pages, CSP, and
passwords never rendered.

## Who sees what

- **After sign-in**:
  - An attendant lands on `/shops/{their shop}/counter`. The `next` parameter is honoured only
    if it is a page the attendant may see.
  - The owner lands as in 005.
- **Attendant layout**: the shop name, the attendant's login, "Counter" and "Sign out". None of
  the owner navigation is shown.
- **Owner pages opened by an attendant**: a `403` "Not available for attendant accounts" page
  with a link to the counter.
- **Owner layout**: adds "Counter", "Shifts", "Price list", "Attendants", and a pending-voids
  badge ("Voids (2)") on every page of that shop (AS3-8).
- **Expired attendant session**: `/login`. The open shift stays open.

## Routes

| Method | Path | Who | Form fields | Calls (API) | Success | Notes |
|---|---|---|---|---|---|---|
| GET | `/shops/{id}/counter` | staff | — | `/shops/{id}/shift`, `/shops/{id}/items?active=true`, machines | counter page in one of the states of research R13 | |
| POST | `/shops/{id}/counter/open` | staff | `float` | `POST /shops/{id}/shifts` | `303` → counter | `409 shift_open`: re-render naming who has it |
| POST | `/shops/{id}/counter/sale` | staff | `submit_key`, `payment`, `gcash_ref`, `item[i]`, `machine[i]`, `qty[i]`, `shown[i]` for i = 0…5 (empty rows ignored) | `POST /shops/{id}/sales` | `303` → counter with a "Recorded: ₱… " notice | `price_changed`: re-render with lines kept, a notice and a new `submit_key`. Field errors go on the row. |
| POST | `/sales/{id}/void` | staff | `reason` | `POST /sales/{id}/voids` | `303` back (counter, or the shift page for the owner) | |
| POST | `/shops/{id}/counter/close` | staff | `counted` | `POST /shifts/{id}/close` | Attendant: summary page (expected, counted, difference, GCash, pending voids) with the session already ended and a "Sign in" link. Owner: `303` → shift page. | |
| GET | `/shops/{id}/attendants` | owner | — | `GET …/attendants` | list plus add form | |
| POST | `/shops/{id}/attendants` | owner | `login`, `password`, `password2` | `POST …/attendants` | `303` → list | Mismatch → `400` re-render, password fields empty |
| POST | `/users/{id}/disable`, `/users/{id}/enable` | owner | — | same | `303` → list | Disable asks for confirmation (005 `data-confirm`) |
| POST | `/users/{id}/password` | owner | `password`, `password2` | `PUT /users/{id}/password` | `303` → list with "Password changed" | |
| GET | `/shops/{id}/catalogue` | owner | — | `GET …/items` | items with kind, price, active, and add, rename, price and retire forms | |
| POST | `/shops/{id}/catalogue` | owner | `name`, `kind`, `price` | `POST …/items` | `303` | |
| POST | `/items/{id}` | owner | `name`, `active` | `PATCH /items/{id}` | `303` | |
| POST | `/items/{id}/price` | owner | `price` | `PUT /items/{id}/price` | `303` | |
| GET | `/shops/{id}/shifts` | owner | `attendant`, `from`, `to` (in the query) | `GET …/shifts` | table plus totals row. Filters stay in the URL. Open shifts show their age; the clock flag is shown. | |
| GET | `/shifts/{id}` | owner | — | `GET /shifts/{id}` | shift summary, sales, voids, adjustments after close; a close form if open | |
| POST | `/shifts/{id}/close` | owner | `counted` | `POST /shifts/{id}/close` | `303` → shift page | |
| GET | `/shops/{id}/voids` | owner | — | `GET …/voids?state=pending` | pending requests with sale details and approve/reject forms | |
| POST | `/voids/{id}/approve`, `/voids/{id}/reject` | owner | `note` | same | `303` → voids | |
| GET | `/shops/{id}/item-totals` | owner | `from`, `to` | `GET …/item-totals` | table per item | |

Amounts are typed as plain numbers (`1240` or `1240.50`). A parse error re-renders with the
message "Type the amount like 1240.50, without commas" (research R3).
