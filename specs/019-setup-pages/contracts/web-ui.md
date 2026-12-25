# Contract: Web Pages and Forms

The agreed look: [`mockups/setup-icons.html`](../mockups/setup-icons.html) for the headers and
[`mockups/plugs.html`](../mockups/plugs.html) for the Plugs page and its forms. Where a mock-up and this page
differ, this page holds. Every control is a shadcn one. How forms open, close, ask and give the focus back is
016's `FormOverlay` ([016 web-ui.md](../../016-item-icons/contracts/web-ui.md)).

## `SetupHeader`

On all seven pages, in place of `PageHeader` and `SetupTabs`. Takes the page's key, the shop and `now`.

- Top to bottom, or beside the picture on a wide window: picture, "Setup", name (the page's `h1`), `now`, what it is
  for; then the tabs. Sizes and spacing are `PageHeader`'s.
- The picture is always there, `aria-hidden`, and never moves.
- Both lines stay on one line and end in "…" when too long. The whole line is still in the page for a screen reader.
- Name, tint and what it is for come from the table in [data-model.md](../data-model.md), never from the page.
- "Add a shop" keeps `PageHeader`: it has no tabs.

What `now` says. Parts are joined by " · "; a part in brackets shows only when it is not zero.

| Page | `now` | With an empty list |
|---|---|---|
| Machines | 6 in use [· 1 without a plug] | 0 in use |
| Plugs | 6 plugs · 1 account; or 6 plugs · a password is needed | 0 plugs · 0 accounts |
| Prices | 6 items · in PHP | 0 items · in PHP |
| Payments | 3 ways to pay, Cash counted, methods not offered left out | 1 way to pay |
| Attendants | 3 attendants [· 1 with a shift open] | 0 attendants |
| Devices | 2 devices [· 1 online] | 0 devices |
| Shop | Liza's Laundry · PHP, as saved | |

One is "1 plug", "1 account", "1 item", "1 way to pay", "1 attendant", "1 device".

## Explanations that leave the headers (FR-005)

| Explanation | Goes to |
|---|---|
| "A new price applies to sales from then on; past sales keep theirs." | Edit item: in the note under the fields, so the picture stays level with Name and Price |
| "A change applies to sales from then on; past sales keep what they were made with." | Edit {method}: under its fields |
| "It is kept sealed and never shown." | Add account and New password: hint of Password |
| "They see only this shop's counter and their own shifts." | Add attendant: hint of the username, after "What they type to sign in." |
| "Each device is enrolled once with a code you show here." | Enrol a device: hint of the device's name, after today's |
| "Scanning reads the shop network only." | the scan form: hint of IP address, after today's |
| "Changes are kept in the change history." | Shop: beside Save |

## The Plugs page

1. `SetupHeader`.
2. **Accounts**: heading with the count, Add account at its right. A row for each account (`#account-{id}`): first
   letter, login, "TP-Link (Tapo app) · password set …", status in words, New password. When the password is refused the
   status is in the warning colour and New password is the main button; otherwise it is an outline button.
3. **Plugs**: heading with the count; Scan the network (main button) and Add by hand (outline) at its right. A row for
   each plug (`#plug-{id}`) exactly as today, with Enable or Disable and its question.

| The shop has | Accounts | Plugs |
|---|---|---|
| no account, no plug | "The plugs need the login of your Tapo app. Add it first, then the shop's plugs can be found." with Add account | not shown |
| no account, plugs | the same | the rows, without the two buttons |
| an account, no plug | the rows | "No plugs yet. Scan the network to find them, or add one by its MAC address.", with the two buttons |

No field on the page. The heading's buttons go under the heading when they do not fit beside it. When a form closes and
the button that opened it is gone, the focus goes to Scan the network.

## The forms of Plugs

| Form | Title | Fields | Save | Closes when saved |
|---|---|---|---|---|
| Add account | Add account | as today | Add the account | yes |
| New password | New password for {login} | Password | Save the password | yes |
| Add by hand | Add a plug by hand | MAC address, IP address (optional), Plug type, Account, Machine | Add the plug | yes |
| Scan | below | | | no |

The MAC address has the hint "Printed on the plug and shown in the Tapo app."

## The scan (`ScanPlugs`)

**Scan the network**

- Account, only when the shop has more than one; then IP address (optional) with its hint.
- Scan the network and Cancel. While it runs the button says "Scanning…", and the form cannot be closed or sent again.
- A refusal is beside its field, or in the form when the field is not shown, and what was typed stays.

**New password for {login}**, when the plugs refuse the account's password

- "The plugs refused this account's password. Save the new one, then scan again.", read out when it appears. The focus is
  on Password.
- Save the password and Cancel. Saved, it is the scan form again, with the account and address as typed and the focus on
  Scan the network. It does not scan by itself. Cancel closes the pop-up, as on every form.

**Plugs found**

- First line: "Whole network at 9:12:40 AM Asia/Manila: 4 plugs found, 2 to add." With an address, the address in place
  of "Whole network". "to add" only when there are any. It takes the focus when the list opens and after each plug
  added, so it is read out with the new number.
- A row for each plug, in the order found: the machine's picture or a plug; its machine's name, "Not assigned" or "Not
  registered"; Registered or New; "P110M · 192.168.1.24 · AA:BB:CC:DD:EE:04".
- A new plug has Machine ("No machine yet" first) with **Add this plug** under it, "Adding…" while it is sent. One that
  is not supported says "That plug type is not supported." and has neither.
- A refusal is at the row it is about, also when it is about something the row has no field for, such as the MAC
  address. The other rows stay as they were.
- After the rows: "Missing a plug? Scan it by its IP address.", after "Every plug found is registered." when that is so.
- None found: "No plugs found. A plug on another subnet does not hear a whole-network scan. Scan it by its IP address,
  shown in the router or the Tapo app."
- **Scan again** goes back to the form with what was typed. **Done** closes. Both are always in sight.
- Closing, or Scan again, while a machine is chosen for a plug not yet added asks "Throw away your changes?".

**Opened by `#scan`**: the form is open when the page shows, if the shop has an account. `#scan` leaves the address at
once. When it closes the focus goes to Scan the network.

## Limits

- 360 px and wider, no sideways scrolling; everything to press at least 44 px high.
- Text at least 4.5:1 on every tint (3:1 for the name), measured where the tint is strongest, in both highlight colours.
- Reduced motion honoured, as in 016.
- Nothing is loaded from outside the site. Status first load stays within 250 KB: it carries none of this.
