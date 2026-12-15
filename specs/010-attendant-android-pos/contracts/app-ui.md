# App UI Contract: Attendant Android app

Visual and interaction contract for the app (research R13). The app shows server data and holds
no rule. Every number, state and message below comes from the API
([attendant-api.md](attendant-api.md)).

## Tokens

### Colour

All pairs meet WCAG AA: at least 4.5:1 for text, and 3:1 for large text and icons.

| Role | Dark (default) | Light | Pairs checked |
|---|---|---|---|
| background | `#121212` | `#FFFFFF` | on-surface 18.7:1 both |
| surface / surface-high | `#1E1E1E` / `#2A2A2A` | `#F4F4F4` / `#E8E8E8` | |
| on-surface | `#FFFFFF` | `#121212` | |
| on-surface-variant (secondary text) | `#B0B0B0` | `#5A5A5A` | dark 8.6 / 7.7 / 6.6:1; light 6.9 / 6.3:1 |
| primary (accent, Pay, selected tab) | `#FFC247` | `#8A5A00` | on background 11.7:1 / 5.9:1 |
| on-primary | `#1A1200` | `#FFFFFF` | 11.6:1 / 5.9:1 |
| error (not recorded, below zero) | `#FF6B6B` | `#B3261E` | 6.8:1 / 6.5:1 |

Each kind has a tile colour, the same in both themes, with white text:

| Kind | Tile | White text |
|---|---|---|
| Washer service | `#1F5FAD` | 6.4:1 |
| Dryer service | `#B5462A` | 5.4:1 |
| Product | `#6B3FA0` | 7.4:1 |
| Service | `#1E7F6B` | 4.9:1 |

Colour never carries meaning alone. Kind tiles also show the kind's icon and name, and every flag
also has a text label (Low, Below zero, Not recorded).

### Type

Inter is bundled in the app (OFL). All sizes are in sp, so they scale with the system font size up
to 200 %.

| Style | Size / weight | Use |
|---|---|---|
| display | 28 / Bold | screen titles (Sell, Shift, Stock) |
| title | 20 / Bold | section heads, sale total |
| body | 16 / Regular | everything else, minimum for content |
| label | 14 / SemiBold | chips, tab labels, tile prices |

### Shape and spacing

- Tiles and sheets use 8 dp corners. Buttons and chips are pills (fully rounded).
- Spacing is on a 4 dp grid: 16 dp screen margin and 8 dp between tiles.
- Touch targets are at least 48 × 48 dp. Item tiles are at least 72 dp tall.

## Navigation

```text
Enrol ─▶ Sign in ─▶ [ Sell | Shift | Stock ]   (bottom tabs, after a shift is open)
                     └─ no open shift ─▶ Open shift (float) ─▶ tabs
Any 401 ─▶ Sign in (with reason)        426 ─▶ Update needed (blocking)
audit_broken ─▶ "Recording has stopped. Call the owner." (blocking)
```

## Components

| Component | Behaviour |
|---|---|
| `KindChips` | All · Wash · Dry · Products · Services. One selected at a time. Filters the grid without a server call. |
| `ItemTile` | Kind colour, icon, name, price, and on-hand for products as the stored unit, unchanged ("22 on hand · sachet"; no pluralising on the phone). Shows a Low or Below zero badge when flagged. One tap adds one; washer and dryer tiles open `MachineSheet` first. |
| `MachineSheet` | Bottom sheet listing the shop's machines of that kind as 56 dp rows. Choosing one adds the line. |
| `SaleBar` | Shown only while the draft has lines, above the tabs: "3 items · ₱ 245.00" (amounts use the shop currency from `GET /me`; ₱ is an example) and a Pay pill. Tap the bar to open `SaleSheet`; tap Pay to go straight to payment. |
| `SaleSheet` | Full-height sheet with the lines and quantity steppers, swipe-to-remove with an undo snackbar, then payment and Confirm. Cash is selected by default; choosing GCash opens the required reference field. Keeps one `submit_key` per draft. |
| `StatusBanner` | Top banner. "Can't reach the shop server — nothing was recorded" (error colour; the draft is kept), or "Prices changed — check the sale" (on `price_changed`). |
| `StockRow` | Product name, on hand, unit, flags and last count. Its actions are Stock in, Write off and Count, each opening a sheet. |
| `ConfirmSheet` | Used for close shift, void request (reason required) and sign out. Destructive actions are never one tap. |

## States every screen handles

Loading shows skeleton tiles, never a blank screen. Empty states say what to do ("No products
yet — the owner adds them in the browser"). Server errors show the message from the API code.
Unreachable shows `StatusBanner` and keeps what was typed.

## Motion and accessibility

- Sheets slide and the sale bar fades, each in 150–250 ms. No animation runs when the system
  animator scale is 0 (Remove animations).
- Every icon-only control has a `contentDescription`. Every tile reads as one TalkBack item, for
  example "Detergent, product, ₱ 15.00, 22 on hand, sachet, low stock".
- Layouts are portrait only and work at 360 dp width with no horizontal scroll at 200 % font size.
