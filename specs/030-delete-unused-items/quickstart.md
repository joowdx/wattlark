# Quickstart: 030

1. `cargo test --test f030_delete_items` and `npm test -- f030`.
2. By hand, on a check server with its own data: add "Try-out" on Prices, open its menu, Delete, confirm: gone after 3
   taps. Add it again: accepted.
3. Sell Wash, void the sale, open its menu: Retire, no Delete.
4. Add a product with 5 units, let Wash use it, Delete: the question names Wash and the 5 units; after it Wash uses
   nothing.
5. Retire Wash: it leaves Active, Retired counts one more. Tap Retired: Put back.
6. On a copy of a shop's data: the numbers of items, sales and stock entries are the same before and after the update.
