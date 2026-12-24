# Contract: Routes, Props and App Fields

No route is added, removed or renamed. Who may use each stays as it is.

## Price list

`GET /shops/{shop}/items` → page `Catalogue`

| Prop | Change |
|---|---|
| `items[]` | gains `icon: string \| null`; `colour: number \| null` is now set for services too |
| `pictures` | new: `{ icons: { service: {icon, name}[], product: {icon, name}[] }, colours: {colour, name}[] }`, in the order shown |
| `suggested_colour` | new: number, for the next product |
| `kinds` | unchanged |

`POST /shops/{shop}/items` and `PATCH /items/{catalogue_item}`

| Field | Rule |
|---|---|
| `icon` | optional string |
| `colour` | optional whole number |

Answers are as today: a redirect to the Price list with a message, or the form again with errors.

| Sent | Error on | Message |
|---|---|---|
| unknown icon | `icon` | "Choose one of the icons shown." |
| an icon of another kind | `icon` | "This icon is for services." / "This icon is for products." |
| a colour outside the set | `colour` | "Choose one of the colours shown." |
| either, for a washer or dryer item | the field sent | "A washer or dryer item has the machine's picture." |

## Other props that carry a picture

Each gains `icon: string | null` beside `colour`:

| Where | Built in |
|---|---|
| Counter items | `resources/counters.rs` |
| Sale lines: Counter, sales, shifts, days | `resources/sales.rs` |
| Item totals | `models/sale.rs` |
| Stock list and one item's stock | `resources/stock.rs`, `handlers/stock.rs` |
| Sales of one item | `handlers/item_sales.rs` |

## Forms that now open over the page

Same routes, fields, rules and messages as today.

| Form | Route |
|---|---|
| Add, edit item | above |
| Add, edit machine | machines `store`, `update` |
| A machine's plug | `PUT /machines/{machine}/plug` |
| Add account, new password | accounts `store`, `PUT /accounts/{account}/password` |
| Add attendant, new password | attendants `store`, `PUT /users/{user}/password` |
| Enrol a phone | `POST /shops/{shop}/phones/enrolments` |
| Reverse a stock entry | `POST /stock-entries/{stock_entry}/reversal` |
| Void a sale | `POST /sales/{sale}/void-requests` |

## Attendant app

`GET /catalogue`: each service and product gains

| Field | Value |
|---|---|
| `icon` | string key |
| `colour` | 0–12 |

Both are left out for washers and dryers. The app must treat a missing or unknown `icon` as the plain
picture of the kind, and a missing or unknown `colour` as teal for a service and 0 for a product. The
installed app ignores both fields.
