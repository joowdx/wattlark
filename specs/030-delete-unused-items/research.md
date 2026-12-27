# Research: 030

## R1. Mark the row, do not remove it

- **Decision**: a deleted item keeps its row with `dropped_ms` set, as a variant that went (025 R6).
- **Rationale**: its prices, stock entries and audit entries point at it and must not change (FR-008). A sale made
  offline can still be accepted (FR-009). Every list already filters on it, so the name is free again.
- **Alternatives considered**: removing the row breaks foreign keys and the offline sale; a new column says the same
  thing twice.

## R2. What "a sale has it" means

- **Decision**: the item, or a variant of it (also one that went), is in `sale_lines`, `sale_line_parts`,
  `sale_add_ons` or a `used` stock entry, or in an undecided held sale; a product that an item of an undecided held
  sale uses counts too.
- **Rationale**: voided sales stay in these tables. 025's `was_sold` also counts deliveries and counts, which FR-002
  leaves out, so it keeps its own meaning.
- **Alternatives considered**: changing `was_sold` would change which variants may go in 025.

## R3. A held sale is found by the item's id in its text

- **Decision**: search the kept text of each undecided held sale for the id.
- **Rationale**: it also works for a record that cannot be read. An id is unique, so a wrong hit is not possible.
- **Alternatives considered**: reading each record by its type misses unreadable ones.

## R4. The item leaves the others first

- **Decision**: in one transaction: check, take it off add-ons and uses as new sets, mark the rows, write the history.
- **Rationale**: the sets are append-only (024, 027), and their history names what went, which needs the item to be
  listed still. Packages refuse, as the owner has to decide what is in them.

## R5. The views are only in the page

- **Decision**: the server sends all items as before; the page shows one view and forgets it when left.
- **Rationale**: it "opens on Active" every time, and the counts need all items.
- **Alternatives considered**: a query in the address would open on Retired again after a reload.
