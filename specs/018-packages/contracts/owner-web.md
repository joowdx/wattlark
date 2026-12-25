# Contract: Owner's Web

Changes to 003, 010, 011, 014 and 016. Drawn in [web.html](../mockups/web.html). Every control is a shadcn component.

## The package form

`Sold for` gets `Package`, first. The form then has, from the top: picture with name and price, `What is in it`, and
the colours. There is no choice of icon.

**What is in it**: a list of parts, each with its quantity and a remove button.

| Part | Fields |
|---|---|
| fixed, `Add an item` | item (`Select`: washing, drying, services, products), quantity (1 to 99) |
| choice, `Add a choice` | name (`Like Detergent`, up to 40 characters), quantity (1 to 99), products (checkbox list in a popover), the usual one (`Select`) |

Items already in a fixed part are not offered again. A choice's first ticked product is the usual one until another
is chosen.

**The price** (research R9), under its field:

| Case | Text |
|---|---|
| follows the sum | `The items cost this separately.` |
| lower | `The items cost ₱140.00 separately, ₱10.00 more than the package.` and `Use ₱140.00` |
| higher | `The items cost ₱140.00 separately, ₱10.00 less than the package.` and `Use ₱140.00` |

**Sent**: `kind`, `name`, `price`, `colour`, `parts[{ name, quantity, items[], usual }]`. A fixed part has one item,
which is also its `usual`, and no name. Errors are in data-model "Rules on save", each at its field. Focus goes to a
part when it is added, and to the next one or the add button when it is removed.

## Prices

A package's row: picture, name, `Package`, price. Under the name its contents,
`1 × Wash, 1 × Dry, 1 × Detergent (Ariel, Surf or Tide)`, and `₱140.00 separately`. On a narrow page the same in its
row.

A refused retire shows the server's message, with the packages named, in the question that asked; only `Close` is left
there. A refused put back shows it in the page's alert, as today.

## Counter

- Packages come first, in the same grid, with their contents under the price.
- A line has its contents under the name: fixed parts as text, each choice as a `Select` labelled `Detergent in Full`,
  its options with units on hand: `Surf · 12 on hand`, `Tide · none on hand`.
- Lines are found by item and picks, as in the app.
- A wash or a dry in a package counts as one sold alone: the customer's name and Pay later are offered (AS2-6).
- `price_changed` for parts is shown under the line with the server's text; the page has the new parts by then. A pick
  that is gone leaves its `Select` empty, `Choose detergent`, and Record off.
- `lines[].parts` is sent as in [attendant-api.md](attendant-api.md).

## Sales, wherever they are listed

Under a package's line, indented: `1 × Wash, 1 × Dry, 1 × Surf`, in one package. In shifts, `No shift`, an order,
the Counter's day, void requests and held records. A held sale with `unknown_parts` says
`Full never had these parts before this sale.` and can be accepted, as with an unknown price.

## Item totals

Beside the days a toggle: `As sold` (first) and `By item`; in the address as `view=items`.

- As sold: a package's row has a button to open it. Under it each item with how many and its share.
- By item: no packages; what was in them is added to the items' own rows.
- Under the table, whenever a share is shown: `The amounts inside a package are its price shared over its items, worked
  out from the prices then, not charged.` By item it starts `The money of packages is shared over their items`.
- Total and `Not paid yet` are the same in both.

## Stock of a product

An entry of a package says `Sale, in Full` where others say `Sale`.

## Queue

| Where | New |
|---|---|
| list | under the name, the washes and dries not done: `Hot wash, 2 × Dry` |
| order's sheet and page | `Bought`, as in the app; loads and questions named as in the app |
| `orders[]` | `items[]`, as in attendant-api |

## Change history

| Entry | Text |
|---|---|
| `set_parts` | `What is in it`, `Full`: `from 1 × Wash, 1 × Dry` `to 1 × Wash, 1 × Dry, 1 × Folding` |
| sale | contents in brackets after the package: `1 × Full (Wash, Dry, Surf)` |

If the check on System finds a row without an entry, it names it `package part` or `sale line part`.

## Page data

| Page | New |
|---|---|
| Prices, Counter | items of kind `package` with `parts[{ name, quantity, items[], usual }]` |
| every sale line | `parts[{ name, kind, quantity, choice }]`, empty without a package |
| Item totals | `view`; rows of packages have `items[{ item_id, name, kind, icon, colour, quantity, amount, unpaid }]` |
| stock entries | `package`, name or null |
