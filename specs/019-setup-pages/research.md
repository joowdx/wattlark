# Research: Setup Pages With One Header, and Accounts Inside Plugs

Everything here was read in the code on `master` at `7f75325`, with features 001 to 016 built. No new
package, table or setting is needed.

## Findings

- **Headers**: each Setup page writes its own into `PageHeader`. Prices and Machines pass a picture made from
  the shop's lists; the other five and Accounts pass none. The text is one to three lines. The tint is a
  value in each page's `layout`.
- **A long line**: at 360 px a line that may not wrap makes `PageHeader`'s text column wider than the screen
  (548 px measured with a long shop name), so its end is lost without "…". With `max-w-full` on that column
  the line is 328 px and cut with "…". Measured in the mock-up, which uses the site's own `PageHeader`.
- **Scan results**: `POST /shops/{shop}/scan` waits for the scan, then redirects to `GET /plugs/scan`, which
  reads the shop's latest scan again from memory. Nothing else uses that page, `plug_scans::latest`,
  `LatestScan` or `Scans::latest`. Adding a plug needs `Scans::found`, for its model and address.
- **After adding a plug** the server redirects to Status, at the new plug.
- **Refusals** go back to the page with the errors and a code in `_code`. A password refused in a scan has the
  code `password_refused`, on the field `account_id`. The scan does not mark the account as refused: only the
  recorder does, when a registered plug refuses. So the pop-up must go by the code, not by the account's row.
- **A refusal can be about a field nobody sees**: `account_id` when the shop has one account, or `mac` of a plug found.
  Today's part shows such a message only if the field is there.
- **A machine that got another plug meanwhile** does not refuse a new one: the new plug replaces it, and the change
  history says so. The spec gave this as an example of a refusal; its example is corrected to a plug that was
  registered meanwhile, which is refused.
- **The form part of 016** (`FormOverlay`, `OverlayForm`, `OverlayPart`) already covers sizes, focus, the
  question before closing and staying open. `EnrolPhone` already changes its title and content after saving,
  from a one-time value the server flashed. The part says nothing to its owner when a form is refused.
- **Links to Accounts**: the banner about a refused password (`http/resources/banners.rs`) and the next step of an
  Offline machine (`actions/machine_statuses.rs`), both to `/accounts#account-{id}`. The next step to scan is
  already `/plugs#scan`. No text in the attendant app leads to either.
- **The API** has its own `/shops/{shop}/scan` and accounts routes, which answer with JSON. They are not pages and
  are not touched.

## Decisions

## R1. One header, fed by one table

**Decision**: A `SetupHeader` component draws the whole top of a Setup page: picture, "Setup", name, the two
lines and the tabs. One table, `lib/setup.ts`, holds for each of the seven pages its name, address, tint and
the line on what it is for. A page gives only its key and its line on what it has now. Its layout takes title
and tint from the same table. `PageHeader` gets `max-w-full` on its text column, which changes nothing on
pages whose text wraps.

**Rationale**: The tabs jump because eight pages each decide their own header. With one component there is
nothing left to decide, so FR-003 holds by build and an eighth page cannot break it.

**Alternatives**: A fixed height in CSS: cuts text off, or leaves a hole, when a font or width changes. Making
each page's text equally long by hand: it is what went wrong.

## R2. The pictures are the site's own data, drawn as SVG

**Decision**: The mock-up's `pages.json` becomes `resources/js/lib/setup-pictures.json`, drawn by a small
`SetupPicture` with `aria-hidden`. Not in `resources/pictures/`.

**Rationale**: About 8 KB for all seven, sharp at any size, nothing to load, and allowed by the content policy.
`resources/pictures/` is packed into the attendant app, which has no Setup pages.

**Alternatives**: Image files: seven requests, and a blank square while they load. Reusing `Mosaic` of the shop's
own pictures: depends on the list, which FR-008 rules out. `Mosaic` stays for the other pages that use it.

## R3. A scan's result is flashed once, and the pop-up keeps it

**Decision**: `plug_scans::store` flashes the result as `scan` and redirects to Plugs. The pop-up takes it when its
form is answered and keeps it until it closes. The results page, its route, `Scan.tsx`, `plug_scans::latest`,
`LatestScan` and `Scans::latest` go. `Scan` keeps only the plugs found.

**Rationale**: It is the way of the enrolment code (016), so the site has one way to answer a pop-up. A flashed
value is not kept in the browser's history, so loading the page again shows it without the pop-up, as the spec
asks.

**Alternatives**: A prop on Plugs with the latest scan: it would be there on every visit, and the page would have to
guess whether to open. A JSON answer fetched by the pop-up: a second way to send forms, with its own errors.

## R4. What is registered follows the page, not the scan

**Decision**: The scan says for each plug whether it was registered when found. While the list is open a plug also
counts as registered when the page's own list of plugs has its MAC address, and its machine's name comes from
there. Adding a plug redirects back to Plugs with a message, no longer to Status.

**Rationale**: After each added plug the page's lists come fresh from the server, so the mark, the machine's name
and the machines still free are right with no second copy to keep in step. The scan's own mark is still needed: a
MAC address is unique across shops, so a plug can be registered in another one.

**Alternatives**: Sending the scan's result again after each added plug: the server would have to remember which
pop-up is open. Marking it in the browser only: wrong when the server refused it.

## R5. The pop-up has three stages

**Decision**: One `FormOverlay` shows the scan form, then the plugs found; or, when the password is refused, the
password form and then the scan form again. What was typed is held by the overlay, not by the form. `OverlayForm`
gains `onRefused(errors)`, called when the server refuses. The scan uses it to see `password_refused`.
A refusal on a field the form does not show is said as the form's own message.

**Rationale**: 016 allows one form at a time and says nothing opens over a form. A stage keeps the pop-up in place
and what was typed safe. `onRefused` is the one thing the shared part lacks; it is optional, so no other form changes.

**Alternatives**: A second pop-up for the password: against FR-017. Reading the refusal from the page's errors: they
belong to whichever form was sent last.

## R6. A machine chosen for one plug leaves the other lists

**Decision**: The list of plugs found holds the choice for each MAC address. A plug's list of machines leaves out
those with a plug and those chosen for another plug found. The server's check stays the one that counts.

**Rationale**: The spec's edge case. `Choice` already takes a value from outside.

**Alternatives**: Letting the server refuse the second one: right, but only after the owner has pressed.

## R7. The address `#scan` opens the scan form, once

**Decision**: Plugs opens the scan form when it is opened at `#scan` and the shop has an account, then takes `#scan`
off the address without asking the server. Without an account nothing opens: the page's first step is there already.

**Rationale**: The links exist. Taking `#scan` off means that loading the page again, or going back to it, is a plain
visit (016 FR-026).

**To be proven**: that the address is already the new one when the page first draws after a visit inside the site. It was
read in Inertia's code but not run. The browser test for AS3-8 comes first and shows it; if it does not hold, the
page reads Inertia's `usePage().url`, which carries the same address.

**Alternatives**: `?scan=1`: a second kind of address for the same thing, and a server that must know of it.

## R8. Accounts moves whole, and its page goes

**Decision**: The account's row, Add account and New password move from `pages/Accounts.tsx` into components used by
Plugs, unchanged in what they say and do. `accounts::index` and its route go; saving an account returns to Plugs.
Plugs gets the plug makers as a prop. The two links lead to `/plugs#account-{id}`.

**Rationale**: FR-011 and FR-012. Nothing outside the project uses the old address, so no redirect is kept (spec,
Assumptions).

**Alternatives**: A second row of tabs inside Plugs: decided against in the spec.

## R9. Where the longer explanations go

**Decision**: As a hint in the form they are about, or beside its button. The table is in
[contracts/web-ui.md](contracts/web-ui.md).

**Rationale**: FR-005: the owner meets each one at the moment it matters.

## R10. Values brought back from a refused form go

**Decision**: The `old` prop of Plugs goes, with the hidden field `back` that nothing reads.

**Rationale**: Forms in a pop-up stay on the page when refused and keep what was typed, so the server need not send it
back. Two copies could disagree.

## R11. Tests

**Decision**: Every AC has a test with its ID in the name, seen failing first:

| ACs | Where |
|---|---|
| AS1-1 to AS1-5, AS1-7; SC-001 | `tests/browser_setup_header.rs`: position of the tabs on all seven pages at three widths, full and empty; contrast; what is read out |
| AS1-2, AS1-3, AS1-6 | `resources/js/__tests__/setup-header.test.tsx` and the tests of each form |
| AS2-1 to AS2-6; SC-005 | `tests/f019_plug_accounts.rs`: props, links and routes; `resources/js/__tests__/plugs.test.tsx`: rows and first step |
| AS3-1 to AS3-9 | `tests/f019_plug_scans.rs`: flash, redirects and refusals; `tests/browser_plug_scan.rs`: the whole way in the pop-up |
| SC-002 to SC-004, SC-006 | `tests/browser_plug_scan.rs`; `tests/browser_a11y.rs` gains the forms of Plugs |
| SC-007 | the owner, listed in `support/parity.rs` |

Tests of 001, 003, 005, 009 and 016 that open the Accounts page, the results page or the forms on Plugs are changed to
the new places and keep their names, because those ACs still hold in their new form. The list is in
[quickstart.md](quickstart.md).

**Rationale**: Constitution V. "To the pixel" can only be measured in a real browser.

## R12. Beside 018

**Decision**: Either can be built first. Both change `Catalogue.tsx`, `ItemForm.tsx` and `support/parity.rs`. Here those
changes are a header, a hint and a line in a list, so whichever comes second puts its own beside the other's.
