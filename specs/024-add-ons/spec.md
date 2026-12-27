# Feature Specification: Add-ons

**Feature Branch**: `024-add-ons`

**Created**: 2026-12-26

**Status**: Approved 2026-12-26. Extended 2026-12-27 as the owner asked; the look of picking waits for their yes. Goes
together with [025 Variants](../025-item-variants/spec.md) and [027 What a service uses](../027-service-supplies/spec.md)

> Changed by [028](../028-own-queues/spec.md): an add-on puts back only the item it is on, not the whole order (AS8-7).

**Input**: User description: "we need to add add-on. basically zero or more option unlike the choice we have. and
then there should be products or services that ARE add on only or choice only." With a photo of a shoe cleaning
shop's poster: cleaning services at ₱199 to ₱449, and under them "Add-ons: Water Repellent ₱120, Partial Reglue
₱150, Sole Unyellowing ₱150, Rush Service ₱99".

**Added on 2026-12-27**: "You can add all four. But I don't know how selection of add-ons look like. Currently choices
look not good. We need to include changing ui in this task for both choice and add-on selection. Of course that should
also include variant selection." The four are: an add-on that some variants do not offer, one that is taken once only,
add-ons for an order that is already recorded, and one add-on for all of several items at once.

## Overview

A customer pays ₱299 for Deep Cleaning and wants the soles unyellowed too, for ₱150 more. Today the attendant sells
two lines that have nothing to do with each other. With three pairs in one sale, nobody can see later which pair
gets its soles done.

With this feature an item can offer **add-ons**: extras that the customer may take with it, none, one or several,
each at its own price. This is how they differ from the choice that packages have (018):

| | Choice | Add-on |
|---|--------|--------|
| Where | In a package | With a wash, a dry, a service or a package |
| How many are taken | Always one of the list | None, one or several |
| At the start | The usual one is picked | None is taken |
| Price | In the price of the package | Its own price, on top |
| How it is picked | On tiles with pictures; a tap picks and closes | On the same tiles; they stay open until Done |

Some things make no sense alone: nobody buys Sole Unyellowing without a cleaning. So each product and service also
says how it is sold:

| Sold | On Sell and the Counter | As an add-on | As a pick in a choice |
|------|-------------------------|--------------|-----------------------|
| On its own (as today) | Yes | Yes | Yes |
| Add-on only | No | Yes | No |
| Choice only | No | No | Yes |

The choice of today is a grey button with a plain list behind it. Choices, variants (025) and add-ons all get one new
look, drawn in two mock-ups that can be clicked: [the app](mockups/app.html) and [the Counter](mockups/web.html). Where
the owner sets the add-ons of an item, and for what each is not offered, is drawn in [Prices](mockups/prices.html).

A **single item** below is one thing, as in 021: Deep Cleaning × 3 has three single items, one for each pair.

Out of scope: a different price for the same add-on with different items; add-ons that are free, required or already
taken; add-ons on add-ons; a wash or a dry as an add-on; adding one to a sale without an order, or to an order that was
released; taking one off a recorded sale other than by a void; a different price for a different pick, or for a size
or colour (that is [025](../025-item-variants/spec.md)); a promised day or time, and putting rush orders first in the
Queue; items sold only as a fixed part of a package.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 018: all items are sold alone too | A product or a service can be Add-on only or Choice only |
| 018 FR-002: a choice holds products | It holds products and services |
| 018: a customer who wants more than the package buys it as its own line | Or as an add-on of the package, when it offers one. The package itself still never changes |
| 014 FR-026 and 018 FR-010: Sell and the Counter list all items | Except those that are Add-on only or Choice only |
| 021 FR-027: each single item has its own row when it asks for a photo or has one | Also when it offers add-ons |
| 018 contracts: a choice is a chip with a list behind it in the app, and a plain list on the Counter | It is a button with the picture of the pick, and opens tiles |
| 014 FR-002 and 021: an order comes from one sale | It can have extra sales of add-ons linked to it |
| 014 FR-032: an order is paid at most once | Each of its sales is paid at most once |
| 021 FR-005: an item asks for a photo as its own setting says | As the strictest setting of the item and the add-ons taken with it says |

All else stays: past sales never change, and the check against the machines counts only washes and dries.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Offer add-ons (Priority: P1)

Liza adds Water Repellent at ₱120 and Sole Unyellowing at ₱150 to the price list. She opens Deep Cleaning and picks
both as its add-ons.

**Why this priority**: Nothing can be taken before it is offered.

**Independent Test**: Give a service two add-ons, save, and see them with the service on the price list. Remove one
and see the change.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the form of a washing, drying, service or package item, **When** the owner opens it, **Then**
   it has Add-ons, empty for a new item, where they pick any number of products and services from the price list,
   each shown with its price.
2. **AS1-2** **Given** the form of a product, **When** the owner opens it, **Then** Add-ons is not there.
3. **AS1-3** **Given** the list to pick from, **When** the owner looks through it, **Then** the item itself, washes,
   dries, packages, retired items and items that are Choice only are not in it.
4. **AS1-4** **Given** an item with add-ons, **When** the owner views Prices, **Then** its add-ons are shown with it.
5. **AS1-5** **Given** an item with add-ons, **When** the owner adds or removes one and saves, **Then** it applies to
   sales from then on, earlier sales show what they had, and the change history says who changed what and when.
6. **AS1-6** **Given** an add-on whose price changes, **When** the owner saves it, **Then** every item that offers it
   offers it at the new price.
7. **AS1-7** **Given** an item that others offer as an add-on, **When** the owner retires it, **Then** the form first
   names those items, and after that none of them offers it. Put back, it is offered by the same items again.
8. **AS1-8** **Given** the form of a product or a service that is not Choice only, **When** the owner opens it, **Then**
   it has One only, which says whether a single item can have it more than once as an add-on. It is on for a new service
   and off for a new product.
9. **AS1-9** **Given** the add-ons of an item with variants (025), **When** the owner picks the values that one is not
   offered for, such as Water Repellent not for Premium, **Then** Prices says so beside that add-on, and the other
   values still offer it. One that would be left with no value is refused, and the message says to remove it.

---

### User Story 2 - Sell an item with add-ons (Priority: P1)

Ana brings two pairs. Jun taps Deep Cleaning twice. Under the second pair he taps Add-ons and takes Sole Unyellowing
and Water Repellent. The total is ₱868: 2 × ₱299, ₱150 and ₱120.

**Why this priority**: It is what was asked for.

**Independent Test**: Sell two of a service and give only the second one two add-ons. The total is right, and the
sale shows the add-ons with the second one.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an item that offers add-ons, **When** the attendant taps it, **Then** it is added at once with
   none taken, and its row shows that there are add-ons. Selling it without any takes as many taps as today.
2. **AS2-2** **Given** that row, **When** the attendant opens its add-ons, **Then** all of them are shown with their
   prices, one tap takes one, and they stay open for more until Done.
3. **AS2-3** **Given** a taken add-on, **When** the attendant taps it again, **Then** one that is One only is off again.
   Any other has + and −, from 0 to 99.
4. **AS2-4** **Given** an add-on that was taken, **When** the sale is shown, **Then** the add-on is under its single
   item with its name, how many and its amount, and the total has it.
5. **AS2-5** **Given** two of the same item in a sale, **When** the attendant takes an add-on for the second, **Then**
   the first does not get it, and the numbered rows show which one has it.
6. **AS2-6** **Given** a single item with add-ons, **When** the attendant removes it, **Then** its add-ons go with it,
   and Undo brings both back.
7. **AS2-7** **Given** a package that offers add-ons, **When** one is taken, **Then** the price and the parts of the
   package stay as they are, and the add-on is on top.
8. **AS2-8** **Given** a product that was taken as an add-on, **When** the sale is recorded, **Then** its units leave
   the stock, and the stock entry names the sale and the item it was added to. An approved void puts them back.
9. **AS2-9** **Given** a product with none on hand, **When** it is taken, **Then** the attendant sees that, and it
   cannot be taken (010 FR-006).
10. **AS2-10** **Given** an add-on that asks for a photo or a name, or that is tracked in the Queue (021), **When** it
    is taken, **Then** the single item it is with asks for the photo, the sale asks for the name, and the sale makes
    an order, each as if the add-on had been sold alone.
11. **AS2-11** **Given** a sale with an add-on that its item does not offer, or at another price, **When** the server
    gets it, **Then** it is refused.
12. **AS2-12** **Given** an add-on that the owner changed or removed while it was in a sale not yet recorded, **When**
    the attendant records the sale, **Then** the app shows what changed first, and nothing is recorded until they
    confirm.
13. **AS2-13** **Given** the owner's Counter, **When** the owner sells the same things, **Then** add-ons work the same.
14. **AS2-14** **Given** Deep Cleaning × 10 in the sale, **When** the attendant opens the add-ons, picks All 10 and taps
    Rush Service, **Then** each of the ten that had none gets one, and one that had it already keeps what it had.
15. **AS2-15** **Given** All, **When** only some have an add-on, **Then** it says how many, such as "1 of 3". A tap
    gives it to the others; when all have it, a tap takes it from all.
16. **AS2-16** **Given** All and a product with fewer units on hand than are still needed, **When** it is tapped,
    **Then** none is given, and the attendant sees how many are on hand.
17. **AS2-17** **Given** the numbers beside All, **When** the attendant taps one, **Then** they see and change the
    add-ons of that single item. The add-ons open at the one whose row was tapped.
18. **AS2-18** **Given** an add-on that is not offered for the variant of the item, **When** the add-ons are opened,
    **Then** it is the last, cannot be taken and says why, such as "Not with Premium".
19. **AS2-19** **Given** a taken add-on, **When** the attendant changes the item to a variant that does not offer it,
    **Then** the app names what will come off before they go on, and it comes off only then.
20. **AS2-20** **Given** a sale with an add-on that is One only more than once with one single item, or that the variant
    does not offer, **When** the server gets it, **Then** it is refused.

---

### User Story 3 - Not sold alone (Priority: P1)

Liza sets Sole Unyellowing to Add-on only. It is gone from the Sell screen, and Jun finds it only with the
cleanings. She sets Downy sachet to Choice only, and it is only a pick in her packages.

**Why this priority**: Asked for in the same words. Without it, the Sell screen fills up with things that nobody buys
alone, and one can be sold by mistake without its item.

**Independent Test**: Set one item to each of the three. Only the first is on Sell, only the first two can be
picked as add-ons, and only the first and the third can be picked in a choice.

**Acceptance Scenarios**:

1. **AS3-1** **Given** the form of a product or a service, **When** the owner opens it, **Then** it has Sold, with On
   its own, Add-on only and Choice only. A new item is on On its own. Washing, drying and packages do not have it.
2. **AS3-2** **Given** an item that is Add-on only or Choice only, **When** the attendant opens Sell or the owner opens
   the Counter, **Then** it is not among the items, and a search there does not find it.
3. **AS3-3** **Given** such an item, **When** the server gets a sale with it as a line of its own, **Then** it is
   refused.
4. **AS3-4** **Given** a product that is a pick in a choice, **When** the owner sets it to Add-on only, **Then** it is
   refused, and the message names the packages to change first.
5. **AS3-5** **Given** an item that others offer as an add-on, **When** the owner sets it to Choice only, **Then** it
   is refused, and the message names those items.
6. **AS3-6** **Given** Prices, **When** the owner views it, **Then** each item that is not sold on its own says so. One
   that nothing on sale offers says that it cannot be sold yet.
7. **AS3-7** **Given** a product that is not sold on its own, **When** the owner or an attendant opens the stock,
   **Then** it is there as any other product, and can be received, counted and written off.
8. **AS3-8** **Given** a changed setting, **When** the owner saves it, **Then** it applies to sales from then on, and
   the change history says who changed it, from what to what, and when.
9. **AS3-9** **Given** an item that is Add-on only or Choice only, **When** the owner adds it to a package as a fixed
   part, **Then** it is accepted, and the package sells as any other.

---

### User Story 4 - A choice between services (Priority: P2)

Liza makes a package Shoe Care: Deep Cleaning, and a choice Finish with Water Repellent (usual) or Deodorizing. Ben
takes Deodorizing. The price is the same.

**Why this priority**: A service can only be Choice only when a choice can hold services. Add-ons work without it.

**Independent Test**: Make a package with a choice of two services, sell it once with each, and see the right
service in both sales at the same price.

**Acceptance Scenarios**:

1. **AS4-1** **Given** the package form, **When** the owner adds a choice, **Then** they can pick products and services
   for it, at least two in all, one of them the usual one. Items that are Add-on only are not in the list.
2. **AS4-2** **Given** a choice with services, **When** the attendant sells the package, **Then** the usual one is
   picked and one tap changes it, at the same price, as with products.
3. **AS4-3** **Given** a picked service that asks for a photo or a name, or that is tracked, **When** the sale is made,
   **Then** it asks and makes an order as if the service were a fixed part of the package.
4. **AS4-4** **Given** a photo taken for a picked service, **When** the attendant changes the pick to one that asks for
   no photo, **Then** the app says that the photo will be erased, and does so only when they go on.

---

### User Story 5 - See the add-ons afterwards (Priority: P1)

Mia did not make the sale. She opens Ana's order in the Queue and sees that only pair 2 gets Sole Unyellowing and
Water Repellent.

**Why this priority**: The person who does the work is often not the one who sold it. An add-on that they do not see
is paid for and not done.

**Independent Test**: Sell two cleanings, one with an add-on. On another tablet the order shows which one has it. The
add-on is on the owner's page of the sale and in Item totals.

**Acceptance Scenarios**:

1. **AS5-1** **Given** an order in the Queue, in the app or on the web, **When** it is opened, **Then** each add-on is
   under the single item it was taken with, with its picture, its name and how many, and with no amount.
2. **AS5-2** **Given** the list of orders, **When** the attendant views it, **Then** an order with add-ons names them.
   When they do not all fit, it says how many more there are.
3. **AS5-3** **Given** a sale in the Shift tab or on any page of the owner that lists what was sold, **When** it is
   opened, **Then** each add-on is under its single item with how many, the price of one and the amount, all as sold.
4. **AS5-4** **Given** an add-on that was renamed, changed in price or retired later, **When** an old sale or order is
   viewed, **Then** it has the name and the price of that sale.
5. **AS5-5** **Given** Item totals, **When** the owner views As sold or By item, **Then** an add-on's money is on the
   add-on's own row, with how many of them were taken as an add-on, and not on the row of the item it was taken with.
6. **AS5-6** **Given** a package with an add-on, **When** the owner opens the package's row, **Then** the shares of its
   parts add up to the price of the package without the add-on.

---

### User Story 6 - Add-ons work offline (Priority: P2)

The Wi-Fi drops. Jun sells a cleaning with Rush Service. When the connection returns, the sale and the order have it.

**Why this priority**: Everything else at the counter works offline (013), so add-ons must too.

**Independent Test**: With the server stopped, sell an item with a product as an add-on. After the server returns,
the sale, its order and the stock are as if it had been online.

**Acceptance Scenarios**:

1. **AS6-1** **Given** no connection, **When** the attendant sells an item with add-ons, **Then** it works as online,
   with the add-ons and prices that the tablet last received.
2. **AS6-2** **Given** add-ons or a Sold setting that the owner changed while the tablet was offline, **When** the
   tablet's sale arrives, **Then** it is stored as it was sold, if that was right at some time before the sale.
3. **AS6-3** **Given** a sale made offline with an add-on that its item never offered before the sale, or at a price it
   never had, **When** it arrives, **Then** it is held for the owner with the reason, and never dropped.

---

### User Story 7 - One way of picking (Priority: P1)

Jun taps Detergent under the package Full. He sees the pictures of Ariel, Surf and Tide with what is left of each, taps
Surf, and is back in the sale. Add-ons and variants look and work alike, so he learns it once.

**Why this priority**: The owner said that choices do not look good now. Add-ons and variants bring two more things to
pick, so the look must be right first.

**Independent Test**: On a tablet and at the Counter, change a choice, pick a variant and take two add-ons. All three
look as in the mock-ups, and what is picked and what cannot be picked is clear without reading a list.

**Acceptance Scenarios**:

1. **AS7-1** **Given** a choice or an add-on to pick from, **When** the attendant opens it, **Then** each thing is a
   tile with its picture, its name and, for a product, its units on hand. An add-on also has its price. The picture is
   about 110 wide at every window size, and at least three tiles are side by side.
2. **AS7-2** **Given** a variant to pick (025), **When** the attendant opens it, **Then** each option has its name and
   one large tile for each value, with the value and its price.
3. **AS7-3** **Given** any of the three, **When** something is picked, **Then** its tile has a ring in the accent
   colour, and one with a picture a tick too. A screen reader says that it is picked.
4. **AS7-4** **Given** something that cannot be picked, **When** it is shown, **Then** its tile is dimmed, stays in its
   place among the choices and variants, and says why in words, such as "None on hand".
5. **AS7-5** **Given** a package in the sale, **When** the attendant looks at its line, **Then** each choice is a button
   that says what the choice is for, such as Detergent, and has the picture and the name of the pick, such as Ariel. A
   tap on it opens that choice alone, and a tap on a tile picks and closes.
6. **AS7-6** **Given** a pick that is gone (018 AS2-10), **When** the line is shown, **Then** its button says what to
   choose, such as "Choose detergent", in the warning colour, and the sale cannot be recorded until one is picked.
7. **AS7-7** **Given** the add-ons, **When** they are open, **Then** what they cost together and Done stay in sight
   while the tiles scroll.
8. **AS7-8** **Given** an add-on that was taken, **When** the sale is shown, **Then** it is under its single item with
   its small picture, name and amount.
9. **AS7-9** **Given** the Counter in a wide window, **When** the owner picks, **Then** the tiles are in a dialog; in a
   narrow one they come up from the bottom, as in the app.
10. **AS7-10** **Given** a screen 360 px wide or a font size of 200 %, **When** something is picked, **Then** no name,
    value or price is cut off, and each tile and button is at least 48 dp high in the app.
11. **AS7-11** **Given** a sale with a package and a service with single items, **When** its lines are shown, **Then** the
   picture of each line is level with its name, and what is under a line has the same small indent for both, at every
   window size.
12. **AS7-12** **Given** an add-on that can be taken more than once, **When** it is taken, **Then** its tile shows how many
   in the corner of the picture, with one less and one more at the foot of the picture.

---

### User Story 8 - Add to an open order (Priority: P2)

While cleaning pair 2 of order 33, Mia sees that the soles are yellow. Ana says yes on the phone. Mia opens the order,
taps Add-ons on pair 2, takes Sole Unyellowing, and records ₱150 as Pay later. The order shows it, and at the counter
Ana pays all that is owed.

**Why this priority**: Without it, a paid sale has to be voided and made again for ₱150. Selling with add-ons works
without it.

**Independent Test**: Record an order, add an add-on to its second item from the Queue, and see it on another tablet.
The first sale is as it was, and there is one more sale of the add-on alone.

**Acceptance Scenarios**:

1. **AS8-1** **Given** an order that was not released, **When** an attendant with an open shift opens it in the app, or
   the owner in the Queue on the web, **Then** each single item that offers add-ons has Add-ons.
2. **AS8-2** **Given** its add-ons, **When** they are opened, **Then** they are what the item offers now, at the
   prices of now. What it already has is marked as taken and cannot be taken off, and one that is One only cannot be
   taken again.
3. **AS8-3** **Given** new add-ons, **When** the attendant goes on, **Then** they see only the new ones and what they
   cost, and record them with cash, GCash or Pay later.
4. **AS8-4** **Given** that record, **When** it is stored, **Then** it is a sale of its own in the shift of whoever made
   it, linked to the order and the single item. The first sale does not change, and no new order number is given.
5. **AS8-5** **Given** the order, **When** anyone opens it in the Queue, **Then** the extra add-on is under its single
   item as the others are. The pages of both sales name the order and each other.
6. **AS8-6** **Given** an order of which more than one sale is not paid, **When** it is shown, **Then** it says all
   that is owed, and one payment pays all of it, with an entry for each sale.
7. **AS8-7** **Given** a tracked service that was Ready, **When** an add-on is added to it, **Then** the service is In
   progress again. A step before that stays as it is, and so do washes and dries.
8. **AS8-8** **Given** a product as an extra add-on, **When** it is recorded, **Then** its units leave the stock, and
   none can be taken with none on hand.
9. **AS8-9** **Given** an extra sale, **When** its void is approved, **Then** only its add-ons leave the order.
   **Given** the first sale, **When** a void is asked for, **Then** the request names its extra sales, and approving
   it voids them too.
10. **AS8-10** **Given** an extra add-on whose setting asks for a photo or a name, **When** it is added, **Then**
    neither is asked: the order has its own by then.
11. **AS8-11** **Given** no connection, **When** an attendant adds to an order that the tablet knows, **Then** it
    works as online. When the order was released or voided elsewhere before it arrives, the extra sale is still
    stored, and the owner sees it with the reason to look at it.
12. **AS8-12** **Given** Item totals, **When** the owner views them, **Then** an extra add-on counts as any add-on, on
    the day it was sold.

---

### Edge Cases

- An item is offered as an add-on and is also sold on its own: both can be in one sale, and both count.
- An item offers add-ons and is itself an add-on of another: as an add-on it offers none.
- A service in a package offers add-ons when sold alone: in the package only the package's own add-ons are offered.
- An add-on is also a fixed part of the package it is taken with: it comes on top, and the stock moves by both.
- An item that is Add-on only or Choice only can be a fixed part of a package, because there it is not offered: it
  comes with it. Premium Cleaning can so include the Water Repellent that is an add-on elsewhere.
- Nothing is left to offer, because all add-ons of an item are retired: the item sells as one without add-ons.
- The customer wants an add-on after the sale was recorded: it is added to the order (User Story 8). When the sale
  made no order or the order was released, one sold on its own is a new sale; for one that is Add-on only, the sale is
  voided and made again.
- An item offers more add-ons than fit on the screen: the tiles scroll, and the total stays in sight.
- A sale has Deep Cleaning × 3 and all three get Rush Service: All 3 and one tap. It is still taken for each one, and
  can be taken off one of them.
- One of ten pairs has two Shoelaces and All is tapped: that pair keeps its two, the others get one.
- Two of the same item with different variants are two lines: All means those of the line it was opened from.
- A sale of 40 of an item: the numbers go on to more rows, and All stays first.
- The owner turns One only on for an add-on that is taken twice in a sale not yet recorded: the app shows it as any
  other change (AS2-12).
- Two tablets without a connection add the same One only add-on to the same pair: both sales are stored, as money was
  taken, and the owner sees the second one with the reason to look at it.
- The extra sale was made in a later shift than the first one: each shift has its own money.
- The add-on taken is the last thing that asked for a photo, and it is removed: the app says that the photos of that
  single item will be erased, and does so only when the attendant goes on.
- A tablet with an app from before add-ons: it is asked to update, as with any version the server does not support.
  What it still had to send stays on the tablet and is sent after the update.

## Requirements *(mandatory)*

### Functional Requirements

**Offering add-ons**

- **FR-001**: Every washing, drying, service and package item MUST be able to offer any number of add-ons, none at
  first. Products MUST NOT offer any.
- **FR-002**: An add-on MUST be a product or a service on the shop's own price list that is not retired, not the item
  itself and not Choice only. It MUST have one price, its own on the price list, wherever it is offered.
- **FR-003**: Retiring an item that is offered as an add-on MUST name the items that offer it, and MUST stop it from
  being offered until it is put back.
- **FR-004**: Prices MUST show the add-ons of each item.
- **FR-025**: Every product and service that can be an add-on MUST have the setting One only: on, a single item can
  have it once; off, up to 99 times. It MUST start on for a service and off for a product. FR-005 applies to it.
- **FR-026**: For an item with variants (025), the owner MUST be able to say for each of its add-ons for which values
  it is not offered. It MUST stay offered for at least one variant on sale. FR-005 applies to it.
- **FR-005**: Only the owner MUST be able to change the add-ons of an item. Each change MUST be in the permanent change
  history and MUST apply only to sales made after it.

**How an item is sold**

- **FR-006**: Every product and service MUST have one of On its own, Add-on only and Choice only. A new one MUST start
  as On its own. FR-005 applies to it.
- **FR-007**: Sell and the Counter MUST NOT list an item that is Add-on only or Choice only, and the server MUST refuse
  a sale that has it as its own line.
- **FR-008**: An item that is Add-on only MUST NOT be a pick in a choice, and one that is Choice only MUST NOT be an
  add-on. A change of the setting that would break this MUST be refused, naming the items to change first.
- **FR-009**: Both MUST be allowed as fixed parts of a package, and MUST have a stock like any other when they are
  products.
- **FR-010**: Prices MUST say which items are not sold on their own, and which of them nothing on sale offers.
- **FR-011**: A choice (018 FR-002) MUST be able to hold services as well as products. A picked service MUST follow the
  settings of 021 as a fixed part does.

**Selling**

- **FR-012**: Adding an item MUST take none of its add-ons and MUST NOT take more taps than today. Its row MUST show
  that it offers add-ons.
- **FR-013**: Add-ons MUST belong to one single item, with a whole quantity from 0 to 99 for each add-on, or 0 to 1
  when it is One only. Each single item that offers add-ons MUST have its own row, numbered as in 021 FR-027 when
  there is more than one.
- **FR-014**: Each add-on taken MUST be shown under its single item with its quantity and amount, and the total MUST be
  the items plus their add-ons. The price and the parts of the item MUST NOT change.
- **FR-015**: Removing a single item MUST remove its add-ons, and Undo MUST bring back both.
- **FR-016**: A product taken as an add-on MUST leave the stock in the same step as the sale, and an approved void MUST
  put it back, under the rules of 010.
- **FR-017**: The strictest photo setting of an item and the add-ons taken with it MUST count for that single item. The
  photos MUST belong to the single item. The settings for the name and the Queue MUST count for an add-on as if it
  were sold alone.
- **FR-027**: With several of the same line, one tap MUST be able to give an add-on to all that do not have it, and
  one to take it from all when all have it. It MUST NOT change how many the others have, and MUST give none when the
  units on hand are not enough for all.
- **FR-028**: Changing the variant of an item MUST take off the add-ons that the new one does not offer, and MUST name
  them first.
- **FR-018**: The server MUST refuse a sale with an add-on that its item or its variant does not offer, that is taken
  more than once although it is One only, or at another price. When any of these changed after the add-on was put in
  the sale, the app MUST show the change before recording.
- **FR-019**: A sale MUST keep, for each add-on, its name, kind, quantity, price and the single item it was taken with.
  Later changes MUST NOT alter them.

**Picking**

- **FR-029**: Choices, variants and add-ons MUST be picked in one look, in the app and on the Counter, as in the two
  mock-ups. It replaces the chip, the sheet with rows and the plain list of 018.
- **FR-030**: Each thing to pick MUST be a tile. For a choice and an add-on it MUST have the picture; for a variant, the
  value. What is picked MUST be marked by more than a colour, and what cannot be picked MUST be dimmed and say why.
- **FR-031**: The line of a package MUST show each pick on a button with the name of the choice, the picture and the
  name of the pick, that opens that choice alone. A pick or a variant that completes the choice MUST close the tiles;
  add-ons MUST stay open until Done, with their total in sight.
- **FR-038**: The pictures of the tiles MUST keep one size of about 110, so a wider window has more tiles and not larger
  ones. In a sale, the picture of a line MUST be level with its name, and everything under a line MUST have one indent:
  20 at the Counter and 40 in the app.

**Adding to an open order**

- **FR-032**: Add-ons MUST be addable to a single item of an order that was not released, by an attendant with an open
  shift and by the owner, from what the item offers at that time and at the prices of that time. Those it has already
  MUST NOT be removable there.
- **FR-033**: They MUST be recorded as a new sale of only add-ons, linked to the order and the single item, in the shift
  of whoever records it, paid by cash or GCash or marked as Pay later. The first sale and its order number MUST NOT
  change. A sale of only add-ons without such a link MUST be refused.
- **FR-034**: An order MUST show what is owed for all its sales together, and one payment MUST be able to pay all of it.
  Each sale MUST be paid at most once.
- **FR-035**: Adding to a service that is Ready MUST put it back to In progress. No photo or name MUST be asked for.
- **FR-036**: Voiding an extra sale MUST take only its add-ons off the order. Voiding the first sale MUST void its extra
  sales with it, and the request MUST name them.
- **FR-037**: Adding MUST work offline. An extra sale whose order was released or voided before it arrived, or that
  repeats one that is One only, MUST be stored and shown to the owner with the reason, and MUST never be dropped.

**Afterwards**

- **FR-020**: The Queue, in the app and on the web, MUST name the add-ons of an order in the list, and MUST show each
  under its single item when the order is opened, with no amounts except what is owed.
- **FR-021**: The sheet of a sale in the app and every page that lists what was in a sale MUST show each add-on under
  its single item with its quantity, price and amount.
- **FR-022**: Item totals MUST count an add-on on its own row, in both views, with how many were taken as an add-on.
  The two views MUST still have the same total (018 FR-025), and add-ons MUST NOT enter the shares of a package.

**Offline and quality**

- **FR-023**: Add-ons MUST work offline under the rules of 013. A sale MUST be stored as it was made if its add-ons,
  prices and Sold settings were right at or before that time, and MUST otherwise be held for the owner.
- **FR-024**: The forms and lists MUST follow the look and the controls of the site and the app, and MUST work by
  touch and screen reader, and on the web by keyboard, from 360 px wide up.

### Key Entities

- **Add-on**: a product or a service that an item offers as an extra, at its own price.
- **Offer**: which add-ons an item has, and for which values of its variants each is not offered; set by the owner and
  known for any time in the past.
- **Sold setting**: whether a product or a service is sold on its own, only as an add-on or only as a pick.
- **One only**: whether a single item can have an add-on more than once; a setting of the add-on.
- **Extra sale**: a sale of only add-ons, linked to an order that was recorded before and to its single items.
- **Add-on taken**: in one sale, the add-on, how many, its name and price then, and the single item it is with.
- **Choice** (from 018): now also holds services.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner puts the poster's eight services and four add-ons on the price list, each service offering all
  four and each add-on set to Add-on only, in under 10 minutes, without help.
- **SC-002**: An attendant takes an add-on for an item in the sale with at most two taps and Done, gives one to all of
  ten items with at most three taps and Done, and sells an item without add-ons with as many taps as before.
- **SC-003**: In 100% of test cases, someone who did not make the sale can tell from the Queue which single item has
  which add-ons, with and without a connection.
- **SC-004**: In 100% of test cases, the total of a sale equals its items plus its add-ons to the centavo, and As sold
  and By item have the same total.
- **SC-005**: In 100% of test cases, units on hand after selling and voiding products as add-ons equal the stock record.
- **SC-006**: 0 sales are recorded with an item on its own that is Add-on only or Choice only, except one made offline
  that was right by an earlier setting or that the owner accepted.
- **SC-007**: In 100% of test cases, changing or retiring an add-on leaves every recorded sale and order as it was.
- **SC-008**: An attendant who has not seen it before changes a choice, picks a variant and takes an add-on, each at the
  first try and without help.
- **SC-009**: An add-on is added to an open order and recorded in under 30 seconds, and in 100% of test cases the first
  sale stays as it was.

## Assumptions

- The poster is the example to design for, not a price list to enter. Its prices stand here only as examples.
- Add-ons are offered with washes, dries, services and packages, because the poster has them with plain services, not
  with packages.
- An add-on costs the same with every item, as on the poster.
- "Zero or more" is meant both ways: any number of the add-ons, and more than one of the same, such as two sachets. A
  service is done once for a pair, so a service starts as One only.
- Nothing asks the attendant about add-ons when an item is tapped, so that selling stays fast. The row shows them.
- "Products or services that are choice only" means services can be in a choice too, so this feature allows it.
- An item that must be both an add-on and a pick, but not sold alone, stays On its own. No such case is known.
- Rush Service is only an add-on with a name. Seeing it in the Queue is what makes the order go first.
- The mock-ups of picking, the lines of the sale, adding to an order and setting the add-ons in Prices are drawn, for the
  owner to accept. Those of the rest of the form (One only, how an item is sold) and the Queue's list are drawn first
  when it is built, and accepted before those screens are made. The owner accepted all of them on 2026-12-27.
- An order that is still open is where something is added, because someone still works on it. After the release, or
  for a sale without an order, it is a new sale.
- This feature is built before 025. The look is built for choices and add-ons here, and 025 uses it for variants. What
  needs variants (AS1-9, AS2-18, AS2-19, AS7-2, FR-026, FR-028) is built with 025.
- The system is deployed: the update carries over what a shop has recorded, and its items start as On its own, without
  add-ons.
- Builds on 003, 010, 013, 014, 018 and 021.
