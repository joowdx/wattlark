# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Laundromat owners. The first install is the author's own shop(s), but the product must work for
other owners from day one, set up without its author present.

The owner uses the screens on a phone at the counter and on a desktop in the back office, on the
shop's LAN. They are comfortable with technical detail: IP addresses, MACs, watts, volts, amps
and plug errors may be shown plainly, with a plain-word cause on top.

Spec 003 will add attendants (counter staff who ring up sales during a shift) as a second role
on the same UI foundation. Today the owner is the only role.

## Product Purpose

Wattlark is the main server of a laundry-shop point of sale. Smart plugs meter every washer and
dryer independently of the attendant; the server keeps an append-only, hash-chained record of
readings and gaps, and (with 003/004) reconciles machine cycles against recorded sales so
unrecorded sales become visible to the owner.

The owner screens (spec 005, redesigned in 006) let the owner set up shops, machines, TP-Link
accounts and plugs; watch each machine's live power and recording state; read every gap and
plug event with its cause; and check storage and the tamper-evident change history.

Success: the owner trusts the record. Every machine is either recording or its gap is shown
with a plain cause, and a first-time owner gets from setup to a recording plug on a phone in
under 10 minutes without help.

## Positioning

The machines are the witness. Wattlark does not rely on the attendant to say what ran: the plugs
record it, gaps are recorded with their cause, and nothing recorded can be changed silently.
It runs entirely on the shop LAN with no internet and no cloud account.

## Operating Context

- One server machine per shop (macOS or Linux), shipped as a single binary; no internet.
- Owner on a phone at the counter or a desktop in the back; other devices on the LAN.
- One owner, several shops possible, at most 20 machines per shop.
- First run: setup only from the server machine, once. Then shop, machines, TP-Link account,
  plug scan and assignment.
- Plugs: TP-Link Tapo P110M, one reading per second per plug.

## Capabilities and Constraints

- Screens: setup, sign-in, shops (create, settings), status (live), machines, accounts, plugs
  and scan, events (filtered, paged), system (storage, change-history check, who changed what),
  error pages. Every 005 capability and rule holds (specs/005-owner-admin-ui/spec.md).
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
