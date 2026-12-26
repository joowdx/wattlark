# Contract: App screens

Look: `mockups/`, drawn first and accepted by the owner (tasks, Gate).

## Sell

- Nothing new to tap, and no list of what is used. A product that is Not sold is not there, nor found by the search.
- The warning, above the total, once for each product:

| On hand | Words |
|---|---|
| 0 or below | `Ariel: none left in stock` |
| fewer than this sale uses | `Ariel: only 1 left in stock` |

- It has a sign and words, is read out once, and does not stop `Record sale`.
- Units on hand on the cards go down with what this sale sells and uses.
- What can still be added depends only on what is sold: with 1 Ariel and a wash that uses it, 1 Ariel can be sold too,
  with the warning.
- One that is sold and not there is refused as today: `Only 1 Ariel left.`

## Queue

An add-on or an item added to an order (024) warns in the same way.

## Stock

- Products that are Not sold are in the list, with the mark `Not sold`.
- Below zero: the units with a minus sign and `Below zero. Count it or type in a delivery.`
- Units and packs: `5,500 ml`, under it `1 jug and 1,500 ml`.
- With a pack, receiving, counting and writing off have two fields, `Jugs` and `ml`, and under them `Together 8,000 ml`.
  An empty field is 0. Both empty cannot be saved, except that a count may be typed as 0.

## Receipt, order, shift

Nothing about what was used.
