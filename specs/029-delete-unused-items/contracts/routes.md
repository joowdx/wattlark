# Routes: 029

## `DELETE /shops/{shop}/items/{catalogue_item}` (`catalogue_items.destroy`)

Owner only. For an item with variants, any of its variants stands for all of them. No body.

| Case | Answer |
|------|--------|
| Deleted | Back to Prices, "NAME deleted." |
| A sale has it | Refused on `item`: "NAME was sold in the meantime, so it cannot be deleted. Retire it instead." |
| In a package | Refused on `item`: "NAME is in PACKAGES. Change that package first." |
| Already gone | Refused on `item`: "NAME is no longer on the list." |
| An attendant, or a tablet | Refused as every owner route |

## Prices page

Each item has `never_sold` and `goes_from` ([data-model.md](../data-model.md)).

| On the page | Words |
|-------------|-------|
| Views | Active (n), Retired (n) |
| Question | "Delete NAME?" |
| Its text | "A and B offer or use it, and will no longer have it." · "Its 12 sachets leave the stock list." · "This cannot be undone." |
| Buttons | Cancel, Delete |
| Empty views | "No active items." · "No retired items." |

## Other words

| Where | Words |
|-------|-------|
| A sale with a deleted item | "NAME is no longer sold." |
| A held sale with a deleted item | "NAME was deleted." |
| History | "Item … deleted — name: NAME" |
