# Data model: 030

No new table or column.

## CatalogueItem

| Field | Change |
|-------|--------|
| `CatalogueItem.dropped_ms` | Also set when the item is deleted. Set only if no sale has the item and no package that is listed has it. Never cleared |
| `CatalogueItem.active` | false once `dropped_ms` is set |
| `CatalogueItem.retired_with_item` | false once `dropped_ms` is set |

States: active ⇄ retired (003); active or retired → deleted (final).

## ItemFamily

| Field | Change |
|-------|--------|
| `ItemFamily.ended_ms` | Set together with `dropped_ms` of all its variants |

## CatalogueRow (page of Prices)

| Field | Meaning |
|-------|---------|
| `CatalogueRow.never_sold` | true if no sale has the item (research R2). With variants, the page needs it true for each |
| `CatalogueRow.goes_from` | Names of the listed items, active or retired, that offer it as an add-on or use it; an item with variants once |

## History

One entry for the item, or for the item with variants, with the action `delete` and its name; one for each item whose add-ons or uses
changed, as today.
