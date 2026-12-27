# Feature Specification: Delete an item that was never sold, and show only the active ones

**Feature Branch**: `029-delete-unused-items`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27

**Input**: User description: "we should be able to delete A product/service/package/wash/dry... ONLY IF there are no
sales attached to it. So, instead of retire, we use delete. Like I could have added an item there but changed my mind
how I structure it. I don't want a unneeded item in my list. Plus we should have a filter for active and retired use
active by default."

"This should not take more than 1 hour." "even 45 minutes is generous."

## Overview

Today an item on Prices can only be retired, and a retired item stays in the list forever. With this feature:

| The item | Its menu offers |
|----------|-----------------|
| Was never sold | Edit, **Delete** |
| Was sold | Edit, Retire |
| Is retired and was never sold | Edit, Put back, **Delete** |
| Is retired and was sold | Edit, Put back |

And Prices has two views, **Active** and **Retired**. It opens on Active.

An item counts as sold when any sale has it: by itself, in a package, as an add-on, or as something a sold service used.
A voided sale counts too, because it stays in the history and names the item. This is the same rule as for payment
methods (015 US9).

Out of scope: deleting one variant of an item (025 stays as it is); deleting several items at once; undoing a delete;
deleting machines, attendants or devices; a filter on Stock, the Counter or the tablet, which offer no retired items.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 003: items are retired, never deleted | One that was never sold is deleted, not retired |
| 016: the menu has Edit and Retire, or Put back | Delete takes the place of Retire for an item that was never sold |
| Prices lists active and retired items together | It shows one or the other, active first |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Delete an item that was never sold (Priority: P1)

Liza added "Shoe Cleaning Basic" and "Shoe Cleaning Deep" as two services, then decided on one service with variants. No
one bought the first two. She deletes them, and they are gone.

**Why this priority**: A mistake or a change of mind should not stay on the price list.

**Independent Test**: Add two items and sell one. The other can be deleted and is gone everywhere; the sold one only
offers Retire.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a product, service, package, wash or dry that was never sold, **When** the owner picks Delete and
   confirms, **Then** it is gone from Prices, Stock, the Counter and the tablets.
2. **AS1-2** **Given** the question whether to delete, **When** it opens, **Then** it names the item and says that this
   cannot be undone; for a product with units on hand it also says how many leave the stock list. Cancel changes
   nothing.
3. **AS1-3** **Given** an item with a sale, also a voided one, one inside a package, one as an add-on, or a sale of a
   service that used it, **When** the owner opens its menu, **Then** it offers Retire and no Delete.
4. **AS1-4** **Given** an item with variants, **When** none of them was ever sold, **Then** the item can be deleted with
   all of them; **When** one was sold, **Then** it can only be retired.
5. **AS1-5** **Given** an item that is in a package, on sale or retired, **When** the owner deletes it, **Then** it is
   refused, and the message names the packages.
6. **AS1-6** **Given** an item that others offer as an add-on, or a product that services use, **When** the owner picks
   Delete, **Then** the question first names those items, and after deleting none of them has it any more.
7. **AS1-7** **Given** the page still offers Delete, **When** a sale of the item is recorded before the owner confirms,
   **Then** it is refused, the message says it was sold in the meantime, and the menu then offers Retire.
8. **AS1-8** **Given** a deleted item, **When** the owner adds one with the same name, **Then** it is accepted as a new
   item with no stock and no past.
9. **AS1-9** **Given** a deleted item, **When** the change history is read, **Then** it says who deleted it, when, and
   its name.
10. **AS1-10** **Given** an attendant, **When** they try to delete an item by any means, **Then** it is refused.

---

### User Story 2 - See only the active items (Priority: P1)

Liza opens Prices and sees what the shop sells now. To put Fold back, she taps Retired and finds it there.

**Why this priority**: Items that were sold can never be deleted, so without this they fill the list for good.

**Independent Test**: With active and retired items, open Prices: only the active ones are there. Tap Retired: only the
others.

**Acceptance Scenarios**:

1. **AS2-1** **Given** active and retired items, **When** the owner opens Prices, **Then** Active is chosen and no
   retired item is listed. Both choices show how many items they have.
2. **AS2-2** **Given** Prices, **When** the owner picks Retired, **Then** only retired items are listed, each with Put
   back, those that are Not sold (027) under their own heading as in Active.
3. **AS2-3** **Given** Active, **When** the owner retires an item, **Then** it leaves the list and the number at Retired
   goes up. Put back from Retired works the other way round. The chosen view stays.
4. **AS2-4** **Given** a view with nothing in it, **When** it is picked, **Then** it says so in one line. In Active,
   Add item is still there.
5. **AS2-5** **Given** Retired is chosen, **When** the owner adds an item, **Then** the page shows Active, with the new
   item in it.
6. **AS2-6** **Given** an active item with a retired variant, **When** the owner opens the item in Active, **Then** the
   variant is shown inside it as today.

### Edge Cases

- A tablet that was offline sold an item that was deleted in the meantime: the sale is held for the owner with the name
  and price the customer paid, and is never lost. Accepting it stores the sale; the item stays deleted.
- An item is deleted while it is in a sale not yet recorded, on the Counter or a tablet: the sale is refused and names
  the item, as with one that was retired.
- A sale that is held for the owner and has the item: the item counts as sold, and cannot be deleted.
- A product with deliveries or counts and no sale: it can be deleted. Its stock entries stay in the history.
- The last wash or dry of the shop is deleted: allowed, as retiring it is.
- Two owners' pages delete the same item: the second is told that it is gone.
- An item was sold only in tests and those sales were voided: it was sold, so it stays, under Retired.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The owner MUST be able to delete an item of any kind, active or retired, that no sale has, after a
  confirmation that names it. Only the owner MUST be able to.
- **FR-002**: A sale has an item when the item, or any of its variants, was sold by itself, in a package, as an add-on,
  or was used by a sold service. Voided sales and sales held for the owner MUST count.
- **FR-003**: The server MUST decide this at the moment of deleting, whatever the page showed, and a refusal MUST say
  why.
- **FR-004**: Prices MUST offer Delete in place of Retire for an item that no sale has, and MUST NOT offer Delete for
  any other.
- **FR-005**: An item in a package that is not itself deleted MUST NOT be deleted; the message MUST name the packages.
- **FR-006**: Deleting MUST take the item off the add-ons and uses of other items, and the question MUST name them
  first.
- **FR-007**: A deleted item MUST NOT be listed or offered anywhere, and MUST free its name.
- **FR-008**: Deleting MUST be in the change history with who, when and the item's name. No sale, stock entry or earlier
  history entry MUST change.
- **FR-009**: A sale made offline with an item deleted in the meantime MUST be kept and shown to the owner, never
  dropped.
- **FR-010**: Prices MUST show either the active or the retired items, with the number of each, and MUST open on the
  active ones.
- **FR-011**: The update MUST NOT change or delete any item, sale or stock of a shop in use.

### Key Entities

- **Item**: a product, service, package, wash or dry on the price list, with its variants. It is active, retired or
  deleted. Deleted is final, and only for one that no sale has.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The owner gets rid of an item that was never sold in at most 3 taps from Prices.
- **SC-002**: In 100% of tested cases an item with a sale, voided ones included, cannot be deleted, and one without any
  can.
- **SC-003**: When Prices opens, 0 retired items are in the list.
- **SC-004**: After the update of a shop in use, every item, sale and stock is the same as before.

## Assumptions

- The words are **Delete**, **Retire** and **Put back**; the two views are **Active** and **Retired**.
- An item that was never sold no longer offers Retire: "instead of retire, we use delete". One that was retired before
  keeps Put back.
- Deliveries and counts alone do not keep an item, because the owner named only sales.
- The attendant app needs no new version: it already shows only what the server offers.
- [028 Own queues](../028-own-queues/spec.md) is independent of this; either can be built first.
