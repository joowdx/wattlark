# Data Model: Item Icons and Colours

## The set (`src/models/item_picture.rs`, not stored)

| Kind | Icon keys (first is the plain picture) |
|---|---|
| service | `stars`, `shoe`, `polo`, `pants`, `dress`, `blanket`, `curtain`, `toy`, `bag`, `folded`, `iron`, `hanger`, `delivery` |
| product | `sachet`, `detergent`, `powder`, `soap`, `pods`, `conditioner`, `bleach`, `stain`, `sheets`, `laundry-bag`, `brush`, `drink`, `snack` |
| washer, dryer | none |

Names are those of the mock-up: "Shoe", "Polo or shirt", "Blanket or comforter", "Stuffed toy", "Folded
clothes", "Pickup and delivery", "Laundry pods" and so on.

| Colour | Name | Colour | Name | Colour | Name |
|---|---|---|---|---|---|
| 0 | Violet | 5 | Red | 10 | Grey |
| 1 | Pink | 6 | Magenta | 11 | Yellow |
| 2 | Indigo | 7 | Sky | 12 | Teal |
| 3 | Amber | 8 | Tan | | |
| 4 | Lime | 9 | Green | | |

Teal is shown first in the form. A key or number is never given a new meaning; new ones are added.

## `catalogue_items` (changed in place)

| Field | Rule |
|---|---|
| `icon` TEXT | New. Not null exactly for a product or a service. One of the item's kind (checked by the action). |
| `colour` INTEGER | Now 0–12. Not null exactly for a product or a service. |

The trigger `catalogue_items_fixed` still refuses a change of id, shop, kind or created time. It no longer
refuses a change of colour.

### Rules (action `catalogue_items`)

- **Create**: `icon` and `colour` may be left out. Left out, `icon` is the plain picture of the kind, and
  `colour` is teal for a service and `suggested_colour(shop)` for a product.
- **`suggested_colour(shop)`**: of colours 0–11, the one the fewest of the shop's products have, retired
  ones included; of several, the lowest number.
- **Update**: either may be sent alone, for an item on sale or retired. Sent with its present value, it
  is no change.
- **Refused**, with nothing saved: an unknown icon or an icon of another kind (field `icon`); a colour
  outside 0–12 (field `colour`); either one for a washer or dryer item (the field that was sent).

## Change history (`audit_entries`, form unchanged)

| Entry | Added data |
|---|---|
| item, create | `"icon": "shoe"`, `"colour": 1`; absent for a washer or dryer item |
| item, update | for what changed only: `"icon": {"from": "stars", "to": "shoe"}`, `"colour": {"from": 12, "to": 1}` |

A picture change alone writes one update entry and no price. No change writes nothing.

## Not changed

Sales, sale lines, prices, stock entries, shifts, cycles and their hashes hold no picture. Pages show an
item's present picture, looked up by item id.

## `resources/pictures/items.json` (drawings, not stored)

An object from icon key to a list of pieces, drawn in order on a 100 × 100 grid:

| Field | Value |
|---|---|
| `d` | path text |
| `fill` or `stroke` | `light`, `deep` or `white`; `light` and `deep` come from the item's colour |
| `opacity` | 0–1, left out when 1 |
| `width` | stroke width, with `stroke` only; ends and corners are round |
| `evenOdd` | true, left out when false |

## `resources/pictures/colours.json` (colour values, not stored)

A list of 13 pairs, `{ "light": "#…", "deep": "#…" }`; the place in the list is the colour's number.

A server test holds both files to the set, both ways: a drawing for each icon and no other, and 13
colours.
