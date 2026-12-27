# Product

<!-- impeccable:product-schema 1 -->

## Platform

web (owner) and Android (attendants, `android/`)

## Users

Laundromat owners. The first install is the author's own shop(s), but the product must work for
other owners from day one, set up without its author present.

The owner uses the screens on a phone at the counter and on a desktop in the back office, on the
shop's LAN. They are comfortable with technical detail: IP addresses, MACs, watts, volts, amps
and meter errors may be shown plainly, with a plain-word cause on top.

Attendants (counter staff) work only in the Wattlark Android app on the shop's enrolled phone
(spec 010): they open and close shifts, ring up sales, ask for voids, and record deliveries,
write-offs and shelf counts. They cannot use the web screens; the owner approves voids, reverses
stock mistakes and reviews everything in the browser, with the device named on each record.

## Product Purpose

Wattlark is the main server of a laundry-shop point of sale. Meters watch every washer and
dryer independently of the attendant; the server keeps an append-only, hash-chained record of
readings and gaps, and (with 003/004) reconciles machine cycles against recorded sales so
unrecorded sales become visible to the owner. Products carry stock, those for sale and those that
only a service uses, such as the detergent of a wash: every sale, what it used, every void,
delivery, write-off and count is an append-only stock entry, so units that went missing with no
sale and no write-off show up by product and week.

The owner screens (spec 005, redesigned in 006) let the owner set up shops, machines, TP-Link
accounts and meters; watch each machine's live power and recording state; read every gap and
meter event with its cause; and check storage and the tamper-evident change history.

Success: the owner trusts the record. Every machine is either recording or its gap is shown
with a plain cause, and a first-time owner gets from setup to a recording meter on a phone in
under 10 minutes without help.

## Positioning

The machines are the witness. Wattlark does not rely on the attendant to say what ran: the meters
record it, gaps are recorded with their cause, and nothing recorded can be changed silently.
It runs entirely on the shop LAN with no internet and no cloud account.

## Operating Context

- One server machine per shop (macOS or Linux), shipped as a single binary; no internet.
- Owner on a phone or a desktop in the back; attendants on the shop's enrolled Android phone,
  which reaches the server over the LAN through a pinned TLS front.
- One owner, several shops possible, at most 20 machines per shop.
- First run: setup once, from a browser on any machine on the shop LAN, with the one-time setup code
  that the server shows in its own output. Then shop, machines, TP-Link account, meter scan and
  assignment.
- Meters: TP-Link Tapo P110M, a smart plug, one reading per second per meter.

## Capabilities and Constraints

- Screens: setup, sign-in, shops (create, settings), status (live), machines, accounts, meters
  and scan, events (filtered, paged), system (storage, change-history check, who changed what),
  error pages, phones, sales, voids, shifts, item totals and stock. Every 005 capability and
  rule holds (specs/005-owner-admin-ui/spec.md).
- Items on the price list can have add-ons, taken with a single item at the sale or added later to an
  order in the queue. An order may so have several sales, and one payment pays them all
  (specs/024-add-ons/spec.md).
- An item can have up to three options, such as size and color, and is then one line on the price list
  with a variant for each combination that is sold (specs/025-item-variants/spec.md).
- The Android app holds no business rule of its own; the server checks every record and decides.
  While the server cannot be reached the app may keep records and send them later (constitution
  4.0.0; planned in specs/013-offline-selling, not built yet).
- Live values at most 2 s old; status for 20 machines usable in under 2 s on a phone.
- All times shown in the shop's time zone, labelled with it.
- English only for now; text kept in one place for later translation.
- Vendor passwords are typed once and never shown again.
- Offline: no CDN, no outside fonts or assets.
- Stack: Laravel 13, Inertia 3, React 19, TypeScript, Tailwind 4, shadcn/ui (plan.md).

## Evidence on Hand

- Bench recordings of real washer and dryer loads (labs/, specs/001). No customer testimonials,
  shop photos or logo exist; do not invent any.

## Product Principles

1. The record is the product: never let the screens suggest data is complete when it is not.
2. Say why, in plain words, then show the detail.
3. Works for a stranger: first run needs no help from the author.
4. Phone at the counter first; the desktop gets more room, not more features.
5. Nothing irreversible without a clear confirmation.

## Accessibility & Inclusion

Spec 005: 360 px width with no horizontal scroll, full keyboard and screen-reader use, live
regions for status changes, 44 px touch targets, an automated accessibility scan on every page.
