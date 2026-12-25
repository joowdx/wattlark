# Feature Specification: The Shop's Own Icon

**Feature Branch**: `020-shop-icon`

**Created**: 2026-12-25

**Status**: Approved 2026-12-25. Wattlark's own mark was redrawn the same day (User Story 5, built first) at the
owner's word: "I need you to redesign the wattlark icon", "I like split lark", "I don't want the color to be confused
with the apps color with green / amba" and "we can use black and white".

**Input**: User description: "be able to add shop icon (?) We keep wattlark. Wattlark branding is the app
brand made by me. Shop be it's own Brand icon where user can upload SVG/PNG/WEBP or the newer av1 was that?
also jpeg. IF JPEG/PNG or whatever other image, we should be rescaling it to the maximum display we use it.
we do not just use the uploaded image directly. it makes loading slow and its heavy. we rescale, reformat to
webp or av1(?) from png/jpg. svg stays as is as it is already optimized a vector." Before it: "what I need is
for us to be able to change the shop settings with this spec", and that there is one server per shop. Then, with
a picture of the bolt beside "Fresh Bubbles" at the top of the side panel: "icon of shop should be displayed here
replacing wattlark icon. If no shop icon we use wattlarks icon." And after the
mock-up: "Black white or transparent should be configurable in settings as well."

## Clarifications

### Session 2026-12-25

- Q: Is there one shop on a server? → A: Yes, one server for each shop. So the sign-in page can greet with it.
- Q: Where does the icon stand, and what without one? → A: In the place of Wattlark's mark beside the shop's name. Without
  one, Wattlark's mark.
- Q: What is behind a see-through logo? → A: White, black or nothing, as the owner sets it.
- Q: Does Wattlark keep a brand? → A: Yes, "Wattlark branding is the app brand made by me". The mock-up with its mark and name at
  the foot of the panel was approved with the spec.
- Q: Which mark, and in which colour? → A: The Split lark, black on white, in the browser tab too. No colour that a
  highlight uses.

Still open: whether an SVG with text that is not turned into shapes is refused (see Edge Cases).

## Overview

Wattlark is the name of the software. The shop that uses it has a brand of its own, and today that brand is
only a name in plain text: beside it stands Wattlark's bolt, as if the shop were called Wattlark. A customer
who is shown a payment code sees the shop's name and nothing they know from the sign above the door.

With this feature the owner gives the shop its own icon, on the Shop page of Setup, by uploading a picture
they already have. It then stands beside the shop's name. Wattlark keeps its own mark and name as the brand
of the software, and the two are never mixed up.

The picture an owner has is often a photo or an export of several megabytes, and the largest place it is
shown is smaller than a playing card. So the upload itself is never what a page loads. The server makes a
small copy of it, once, and only that is kept and shown. A vector drawing (SVG) is already small and sharp at
every size, so it is kept as it is.

### Where each brand stands

| Place | The shop's icon | Wattlark |
|-------|-----------------|----------|
| Side panel, beside the shop's name | Yes, in place of Wattlark's mark. Without one, Wattlark's mark | Mark and name at the foot of the panel, once the shop has an icon |
| The menu that switches between shops | Beside each shop's name. Without one, Wattlark's mark | No |
| Setup › Shop, in the form | Yes, with its preview | No |
| Sign-in page | Yes, with the shop's name, when the server has one shop | Mark and name: at the foot of the page once the shop has an icon, as today without one |
| Payment card that the customer looks at, on the Counter and on the tablet | Yes | No |
| Attendant app, sign-in | Yes, beside the shop's name | Mark and name: at the foot once the shop has an icon, at the top without one, as on the site |
| Attendant app, account sheet | Yes, beside the shop's name | The app's name and its icon on the tablet, as today |
| Browser tab, first-time setup, error page | No | As today |

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 011 FR-016: the site draws every picture; "the owner uploads nothing" | The shop's icon is the one picture the owner uploads. Machines and items stay as they are |
| 005: the Shop page has a name, a time zone, a gap threshold and a currency | It has an icon too, above the name, and what stands behind the icon: white, black or nothing |

Out of scope: icons for attendants, machines, items or payment methods; drawing, cropping or turning a
picture in the site; colours or a theme taken from the icon; letting the owner change Wattlark's mark or name; the shop's
icon on printed paper; an icon on the "Add a shop" page (it is added afterwards on the Shop page); the wall of
pictures on the sign-in page, which is a change to [011](../011-owner-web-look/spec.md); the fixed picture at
the top of the Shop page ([019](../019-setup-pages/spec.md)), which stands for the page and not for the shop.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner gives the shop its icon (Priority: P1)

Liza has her laundry's logo on her computer. She opens Setup › Shop, chooses the file and sees at once how it
will look. She saves. From then on her logo stands beside the shop's name on every page.

**Why this priority**: It is the feature. The other stories only show the icon in more places or keep it light.

**Independent Test**: Upload a logo on the Shop page, save, and see it beside the shop's name on another page.
Change it, then remove it.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a shop without an icon, **When** the owner opens Setup › Shop, **Then** the form has an
   icon field that says there is none yet, which kinds of file it takes and how large they may be.
2. **AS1-2** **Given** that form, **When** the owner chooses a picture, **Then** they see it as it will be
   shown, at its largest and its smallest size, before anything is saved.
3. **AS1-3** **Given** a chosen picture, **When** the owner saves the settings, **Then** the icon stands beside
   the shop's name at the top of the side panel, in the place of Wattlark's mark, on this page and on every page
   opened after it.
4. **AS1-4** **Given** a shop with an icon, **When** the owner chooses another picture and saves, **Then** the
   new one replaces it everywhere on the site, and no page opened after that shows the old one.
5. **AS1-5** **Given** a shop with an icon, **When** the owner removes it and saves, **Then** Wattlark's mark
   stands beside the shop's name again, and every other place looks as it did before the shop had an icon.
6. **AS1-6** **Given** a chosen picture or a removal that is not saved, **When** the owner leaves the page,
   **Then** the shop's icon is as it was.
7. **AS1-7** **Given** a file the site cannot take, **When** the owner saves, **Then** a sentence beside the
   field says why and what to do instead, the present icon stays, and what was typed in the other fields is
   still there.
8. **AS1-8** **Given** an icon was added, changed or removed, **When** the owner opens the change history,
   **Then** it says which of these was done, when and by whom.
9. **AS1-9** **Given** a shop with an icon, **When** the owner looks at the side panel, **Then** Wattlark's mark
   and name stand at its foot.
10. **AS1-10** **Given** a shop with an icon, saved or just chosen, **When** the owner picks White, Black or
    Transparent as its background, **Then** the form shows the icon that way at once, and after saving it stands
    that way in every place.
11. **AS1-11** **Given** the background is Transparent, **When** the owner looks at the form, **Then** it shows the
    icon both on the dark of the site and on the white of the payment card.

---

### User Story 2 - A heavy picture becomes a light one (Priority: P1)

Liza's logo is a photo from her phone, 12 megapixels and 6 MB. She uploads it as it is. The pages stay as fast
as before, because what they load is a small copy.

**Why this priority**: The owner asked for it in so many words. Without it, one upload makes every page slow on
every phone in the shop.

**Independent Test**: Upload a large file of each kind and compare what a page loads with what was uploaded.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a PNG, JPEG, WebP or AVIF larger than the icon is ever shown, **When** it is saved,
   **Then** what is kept is a WebP picture no larger than the largest place needs, whole and in its own
   proportions.
2. **AS2-2** **Given** a picture smaller than that, **When** it is saved, **Then** it is not made larger.
3. **AS2-3** **Given** an SVG, **When** it is saved, **Then** the drawing is kept as it was uploaded and is
   sharp at every size.
4. **AS2-4** **Given** an icon was saved, **When** any page is opened, **Then** the file that was uploaded is
   not what the page loads, unless it was an SVG, and the server no longer has it.
5. **AS2-5** **Given** a photo taken with the phone held sideways, **When** it is saved, **Then** the icon
   stands upright.
6. **AS2-6** **Given** a photo that says where it was taken, **When** it is saved, **Then** the kept picture
   does not say it, nor anything else about the camera or the person.
7. **AS2-7** **Given** a picture with a see-through background, **When** it is shown, **Then** what is
   behind it is the background the owner picked, and its edges are clean.
8. **AS2-8** **Given** a picture that is not square, **When** it is shown, **Then** all of it is seen, centred
   in the square, neither cut nor stretched.
9. **AS2-9** **Given** an SVG with a script in it or a link to something on another site, **When** the icon is
   shown or opened by its own address, **Then** the script does not run and nothing is fetched.

---

### User Story 3 - The sign-in page greets with the shop (Priority: P2)

Liza opens the site in the morning. The sign-in page shows her shop's icon and name. Wattlark's mark is there
too, as the maker of the software.

**Why this priority**: It is the first thing seen each day, but the shop can be run without it.

**Independent Test**: Save an icon, sign out and look at the sign-in page. Then remove it and look again.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a server with one shop that has an icon, **When** the sign-in page is opened, **Then**
   it shows the shop's icon and name, and Wattlark's mark and name apart from them.
2. **AS3-2** **Given** a server with one shop without an icon, **When** the sign-in page is opened, **Then** it
   shows the shop's name in text, with Wattlark's mark and name as today.
3. **AS3-3** **Given** a server with no shop or with several, **When** the sign-in page is opened, **Then** it
   names no shop and shows only Wattlark, as today.
4. **AS3-4** **Given** a person who is not signed in, **When** they open the sign-in page, **Then** they learn
   nothing more about the shop than its name and its icon.

---

### User Story 4 - The customer and the attendant see the shop's icon (Priority: P3)

Mia pays by GCash. The tablet turned towards her shows the logo from the sign outside, the shop's name, the
code and the amount. She knows whom she is paying.

**Why this priority**: It is where the brand meets a customer, but it needs the attendant app to change as
well. The website is complete without it.

**Independent Test**: With an icon saved, open a payment on the Counter and on an enrolled tablet, also after
the tablet has lost its connection.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a shop with an icon, **When** a payment card is shown on the Counter or on the tablet,
   **Then** the icon stands with the shop's name at its top, and the payment code is as large as before.
2. **AS4-2** **Given** a shop with an icon, **When** an attendant opens the app's sign-in or their account
   sheet, **Then** the icon stands beside the shop's name.
3. **AS4-3** **Given** the owner changed or removed the icon, **When** the tablet next gets the price list from
   the server, **Then** it shows the shop as the site does.
4. **AS4-4** **Given** a tablet without a connection, **When** a payment card is shown, **Then** it has the icon
   the tablet last got.
5. **AS4-5** **Given** the icon is an SVG, **When** the tablet shows it, **Then** it looks as it does on the
   site.
6. **AS4-6** **Given** a shop without an icon, **When** the same screens are opened, **Then** they look as they
   do today, and the app's sign-in has Wattlark's mark and name at its top.

---

### User Story 5 - Wattlark has a mark of its own (Priority: P1)

Wattlark's mark is the Split lark: a bird cut in two by a bolt, black on white. It is the same bird beside the
shop's name, on the sign-in page, in the browser tab and on the device's home screen. It has no colour, so it is
never taken for the highlight, a good result or a warning.

**Why this priority**: The shop's icon takes the place of this mark and can be removed again, so the mark comes
first. It needs nothing from the other stories.

**Independent Test**: Open a page and the sign-in page in each highlight, look at the browser tab, and find the app
on the device's home screen.

**Acceptance Scenarios**:

1. **AS5-1** **Given** any highlight, **When** the owner looks at the side panel or the sign-in page, **Then**
   Wattlark's mark is the Split lark in black on white.
2. **AS5-2** **Given** any page, **When** the owner looks at the browser tab, **Then** it has the same mark.
3. **AS5-3** **Given** a device with the attendant app, **When** the attendant looks at its home screen, **Then** the
   app's icon is the same mark, whole in every shape the device cuts it to.

### Edge Cases

- The file's name says PNG but it is something else: what the file holds decides, not its name.
- The file is damaged or only partly there: refused, "This picture cannot be read. Try another file."
- A kind the site does not take, such as HEIC from an iPhone, GIF, PDF or an Illustrator file: refused, with the
  kinds it does take.
- The file is over the size limit, or small as a file but enormous as a picture: refused before the server
  spends long on it, and selling and metering go on as usual meanwhile.
- An SVG over its limit usually has a photo inside: refused, "This SVG is too heavy, usually because it has a
  photo in it. Export it as PNG instead."
- An SVG with text that is not turned into shapes: refused, because each device would show it in another font. The
  owner turns the text into shapes in their drawing program, or exports the logo as PNG. (Added by the plan,
  research R5; the owner has not confirmed it yet.)
- An SVG that says neither its size nor its view box: refused, because a browser would cut it where the tablet shows it
  whole. (Added by the final review, for FR-017 and AS4-5.)
- A moving picture: its first frame is kept, still.
- A device that was just enrolled has not had the price list yet, so its first sign-in shows the shop's name alone.
- A logo that cannot be seen on its background, such as a white one on White, or a white one on Transparent on the
  payment card: the preview shows this before it is saved, and the owner picks another background.
- A picture with nothing see-through in it: the background is seen only beside it, where the picture is not square.
- A very wide logo with small letters: shown whole, so it is small. The preview at the smallest size shows it.
- The connection drops during the upload: nothing is changed, and the owner can save again.
- The icon cannot be loaded by a page: the shop's name is still there and nothing else on the page moves.
- The settings are saved from two browsers at once: the last one saved counts, as for the other settings.
- The change history is broken: a new icon is refused as every change to the settings is.
- The disk is full: the present icon stays, and the owner is told that the picture could not be kept.

## Requirements *(mandatory)*

### Functional Requirements

**Choosing the icon**

- **FR-001**: The owner MUST be able to add, change and remove one icon for each shop on Setup › Shop, in the
  form of the other settings and saved with them. A shop MUST NOT need one.
- **FR-002**: The site MUST take SVG, PNG, JPEG, WebP and AVIF, MUST go by what the file holds and not by its
  name, and MUST refuse every other kind.
- **FR-003**: A PNG, JPEG, WebP or AVIF MUST be taken up to 10 MB and 50 megapixels, and an SVG up to 200 KB. The
  form MUST say the kinds and the sizes before a file is chosen.
- **FR-004**: The form MUST show the chosen picture before it is saved, at the largest and the smallest size at
  which the site shows it, on the background picked. With Transparent it MUST show the icon on the dark of the site
  and on the white of the payment card.
- **FR-005**: A refusal MUST stand beside the field, say the reason and what to do, and leave the present icon and
  everything typed in the form as they were.
- **FR-006**: Only the owner MUST be able to change the icon.
- **FR-007**: Adding, changing and removing the icon, and changing its background, MUST each be recorded in the
  change history.
- **FR-024**: The owner MUST be able to pick the background of the shop's icon, White, Black or Transparent, in the
  same form and saved with it. It MUST be White until the owner picks another, and MUST stay when the picture is
  replaced. Without an icon the form MUST NOT ask for it.

**Keeping it light**

- **FR-008**: From a PNG, JPEG, WebP or AVIF the server MUST make one WebP picture and keep only that. The uploaded
  file MUST NOT be kept or shown.
- **FR-009**: That picture MUST be no larger than the largest place the icon is shown needs on the sharpest screen
  in use, and never over 512 by 512 pixels. It MUST keep its proportions, and MUST NOT be made larger than it was.
- **FR-010**: That picture MUST be at most 100 KB.
- **FR-011**: That picture MUST stand upright, keep its see-through parts, and carry no place, camera, date or
  name from the original.
- **FR-012**: An SVG MUST be kept as uploaded. Nothing in it MUST ever run, and nothing MUST be fetched because of
  it, on a page or at its own address.
- **FR-013**: Making the picture MUST need no internet, and neither the upload nor the icon MUST be sent anywhere
  outside the shop's network.
- **FR-014**: Uploading a picture MUST NOT delay sales, readings or live status.
- **FR-015**: A page MUST NOT load an icon again that the browser already has, and MUST show a changed one the
  first time it is opened after the change.

**Showing it**

- **FR-016**: The icon MUST be shown in the places of "Where each brand stands" and in no other. It MUST always
  stand with the shop's name, except in the narrow side panel, where the name is given to screen readers and as
  a tooltip.
- **FR-017**: The icon MUST be shown whole and centred in a square with rounded corners, on the background picked
  (FR-024), neither cut nor stretched, and the same way in every place.
- **FR-018**: The place of the icon MUST be held while it loads, so that nothing on the page moves.
- **FR-019**: Without an icon, Wattlark's mark MUST stand beside the shop's name in the side panel and in the menu
  of shops. Every other place MUST look as it does today, except the sign-in page (AS3-2).
- **FR-020**: The icon MUST NOT be told to a screen reader where the shop's name stands beside it.
- **FR-021**: Wattlark's mark and name MUST stay as the brand of the software: at the foot of the side panel when
  the shop's icon takes the place of the mark, on the sign-in page, the first-time setup and the error page, in
  the browser tab, and as the name and icon of the attendant app. The owner MUST NOT be able to change them.
- **FR-025**: Wattlark's mark MUST be the Split lark in black on white, the same drawing in every place of FR-021,
  and MUST NOT change with the highlight.
- **FR-022**: The sign-in page MUST show the shop's icon and name when the server has exactly one shop, and
  nothing else about it.
- **FR-023**: The attendant app MUST get the icon with the price list, keep it for use without a connection, and
  show an SVG and the background as the site does.

### Key Entities

- **Shop**: gains at most one icon.
- **Shop icon**: belongs to one shop: the picture as it is shown, whether it is a drawing (SVG) or a made WebP
  picture, its background, and when it was set. The file it was made from is not part of it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner with a logo on their device puts it on the site in under 1 minute, without help.
- **SC-002**: For a set of at least 20 real logos and photos of all five kinds, up to 10 MB each, the kept icon is
  at most 100 KB, or at most 200 KB for an SVG, in 100% of cases.
- **SC-003**: Shown the icon beside the original at the size it is used, the owner sees no difference in quality for
  at least 19 of those 20.
- **SC-004**: A 10 MB picture is saved and shown within 5 seconds of its arrival on the shop's server.
- **SC-005**: With an icon, a page is ready to use no later than without one, within 100 milliseconds, on a phone in
  the shop.
- **SC-006**: In 100% of test cases, a file that is damaged, too large or of another kind is refused and the shop's
  present icon stays, and an SVG made to do harm does none.
- **SC-007**: While the largest allowed picture is being saved, no reading is lost and a sale is recorded as fast as
  usual.
- **SC-008**: Asked whose software it is and whose shop it is, a person who sees the sign-in page for the first time
  answers both rightly.

## Assumptions

- "The newer av1" is AVIF, the picture format made from the AV1 video format. It is taken as an upload.
- WebP is what the server makes, not AVIF. At the size of an icon the two differ by a few kilobytes, and WebP is
  shown by every browser and tablet the software supports, while AVIF needs Android 12 and the attendant app
  runs from Android 8.
- "The maximum display we use it" is read as the largest place in the table above, on a screen with up to three
  dots for each point. The plan names the exact size; 512 pixels is the most it can be.
- An SVG is kept as it is, so its limit is lower: 200 KB is far more than a drawn logo needs.
- There is one server per shop, so the sign-in page can greet with the shop. The software still allows several
  shops on a server; then no single one can be named there.
- The shop's name and icon may be seen by anyone on the shop's network, as they are on the sign outside.
- White is the background until the owner picks another, because most logos are made for paper. An owner who wants
  another colour uploads a picture that has it.
- Transparent means that the icon stands on whatever the page has there: dark on the site and in the attendant app,
  white on the payment card.
- "We keep wattlark" is read as: the software's brand stays in sight. So when the shop's icon takes the place of
  Wattlark's mark, that mark and the name move to the foot of the side panel.
- The old icon is not kept when it is replaced; the owner has the file.
- The website comes first (US1 to US3). The attendant app (US4) can follow on its own.
- The form is built on the Shop page as [019](../019-setup-pages/spec.md) leaves it, so 019 comes first.
- The server is not deployed and holds no old data, so no shop needs converting.
- [mockups/brand.html](mockups/brand.html) shows the Shop page, the side panel and the sign-in page, with the
  background as a setting and a switch for the other choices.
