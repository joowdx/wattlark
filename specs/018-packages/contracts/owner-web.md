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
there. A refused put back shows it in an alert on the page, which is new: a destructive `Alert` with
`errors.active`, filled by `onError` and emptied by `onStart` as in `resources/js/pages/Plugs.tsx`; `FormError` does
not show a refusal that has a field.

## Counter

> [024](../../024-add-ons/spec.md) (User Story 7) replaces the `Select` of a choice with a picture button and tiles.

- Packages come after washing and drying, in the same grid, with their contents under the price.
- A line has its contents under the name: fixed parts as text, each choice as a `Select` labelled `Detergent in Full`,
  its options with units on hand: `Surf · 12 on hand`, `Tide · none on hand`, which cannot be picked.
- Lines are found by item and picks, as in the app.
- A wash or a dry in a package counts as one sold alone: the customer's name and Pay later are offered (AS2-6).
- `price_changed` for parts is shown under the line with the server's text; the page has the new parts by then. A pick
  that is gone leaves its `Select` empty, `Choose detergent`, and Record off.
- `lines[].parts` is sent as in [attendant-api.md](attendant-api.md).

## Sales, wherever they are listed

Under a package's line, indented, a list of what is in one package: picture, name, `× 1`; `In each` above them when
there were more packages than one. The sale's picture and its time stand at the top of its card. In shifts,
`No shift`, an order and the Counter's day. In held records it is text, `1 × Wash, 1 × Dry, 1 × Surf`. On Voids, where
the whole sale is the title of a row, the contents stand under the title, before `Sold ...`, one line for each package:
`Full: 1 × Wash, 1 × Dry, 1 × Surf`.

**The order of a sale** has the customer's name: `Order 28 · Ana` in shifts, `No shift`, the Counter's day and void
requests, `Order 28 · Ana, paid later` behind a method's total, and `28 Ana` under `Not paid when it closed`, as under
`Paid for earlier orders`. Only the number without a name, or once it is erased.

A held sale with `unknown_parts` says `Full never had these parts before this sale.` and can be accepted, as with an
unknown price.

## Items

The page was called Item totals until 019. Beside the days a toggle: `As sold` (first) and `By item`; in the address as
`view=items`.

- As sold: a package's row has a button to open it. Under it each item with how many and its share.
- By item: no packages; what was in them is added to the items' own rows.
- Under the table, whenever a share is shown: `The amounts inside a package are its price shared over its items, worked
  out from the prices then, not charged.` By item it starts `The money of packages is shared over their items`.
- Total and `Not paid yet` are the same in both.
- `Show` and `Clear` keep `view`, and the toggle keeps the days.

## Stock of a product

An entry of a package says `Sale, in Full` where others say `Sale`.

## Queue

| Where | New |
|---|---|
| list | under the name, the washes and dries not done: `Hot wash, 2 × Dry`; at most two lines, then `+3 more`; in a machine `Hot wash in Washer 1, running`, with the comma the web has today |
| order's sheet and page | `Bought`, as in the app, with pictures; loads and questions named as in the app; the steps on the page say the name too, `Hot wash put in Washer 1`, with its number only when the order has that name more than once; `To check` keeps `wash 2` |
| `orders[]` | `items[]`, as in attendant-api |

## Change history

| Entry | Text |
|---|---|
| `set_parts` | `Item #1a2b3c4d changed — what is in it: 1 × Wash, 1 × Dry to 1 × Wash, 1 × Dry, 1 × Folding`; the first set, whose `from` is null, shows only `what is in it: 1 × Wash, 1 × Dry` |
| sale | contents in brackets after the package: `1 × Full (Wash, Dry, Surf)` |

If the check on System finds a row without an entry, it names it `package part` or `sale line part`.

## Page data

| Page | New |
|---|---|
| Prices, Counter | items of kind `package` with `parts[{ name, quantity, items[], usual }]` |
| every sale line | `parts[{ item_id, item_name, item_kind, quantity, choice }]`, as in attendant-api, empty without a package |
| every sale | `order` `{ id, number, name }`, name null when there is none or it is erased; the app's API keeps `{ id, number }` |
| Items | `view`; rows of packages have `items[{ item_id, name, kind, icon, colour, quantity, amount, unpaid }]` |
| stock entries | `package`, name or null |
| held record | `wrong_parts` `{ item }`, the first package in it that never had its parts, or null; as `wrong_price` |
