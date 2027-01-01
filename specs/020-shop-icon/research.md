# Research: The Shop's Own Icon

Read in the code on `master` at `8584555`. The picture libraries were tried in a scratch project outside the
repository, on macOS and in `rust:1.100-alpine3.23`, the image our server is built in.

## Findings

- **Shop settings**: `PATCH /shops/{shop}` (`shops::update`) checks one struct, and `actions::shops::update` writes the row
  and one change-history entry in the same transaction. The JSON API has a struct of its own for the same action.
- **Uploads**: the picture of a payment code arrives as an `UploadedFile`; it is read in `spawn_blocking`, and its size in
  pixels is checked before it is decoded. The framework takes a form of up to 16 MB, saves its files in a temporary
  folder, deletes them after the request, and gives `None` for a file not chosen. Files also arrive with `PATCH`.
- **A form over 16 MB** gets a `413` before any of our code runs, so no message can stand beside the field.
- **Headers**: `security_headers` puts `cache-control: no-store` and the site's content policy on every answer, also on one
  that already has its own. The policy allows pictures from the site and `data:`, not `blob:`.
- **Shops are read on every page** (`HandleInertiaRequests`), whole rows. A picture in that table would be read each time.
- **Sign-in** gets no props. A guest gets no shops.
- **The app** gets prices with `GET /catalogue` and keeps the last answer of each kind in `ShopCache`, as JSON in SQLite. A
  new enrolment empties it. It ignores fields it does not know, and has no library for pictures. Android 8, its
  oldest, reads WebP with see-through parts, but no SVG.
- **Sizes on the approved mock-up**, in points: preview 96 and 36, sign-in 64, payment card 56, side panel 36, menu of shops
  28.
- **The built mark (US5)** was made before this plan. `Dockerfile` copies `public/favicon.ico` by name and not
  `public/favicon.svg`, so the server's image would answer the browser tab's picture with a 404.

What was measured, on an Apple M-series computer:

| 8660 x 5770 (50 megapixels) | Read | Make 288 px | WebP, quality 90 | Memory at most |
|---|---|---|---|---|
| JPEG, 6.3 MB | 0.08 s | 0.25 s | 6.4 KB | 255 MB |
| PNG, 63 MB | 0.24 s | 0.25 s | 6.5 KB | 321 MB |
| WebP, 0.5 MB | 0.33 s | 0.25 s | 6.5 KB | 248 MB |
| AVIF, 0.7 MB | 0.21 s | 0.25 s | 6.4 KB | 438 MB |

- The same photo without loss is 36 to 43 KB. Noise in every channel, the worst there can be, is 154 KB at
  quality 90 and still 116 KB at 20.
- A photo in the wide colours of a phone (Display P3) is off by 5.2 of 255 on average when its colour profile is dropped, and
  by 0.8 when it is turned into sRGB first.
- `avif-decode` ignores a turn or mirror stored in the file: a turned AVIF comes out lying down.
- `resvg` asks its options for every outside picture, and gets none when they say so. A drawing that nests copies a
  million deep is refused in 0.06 s ("nodes limit reached"); one with 100,000 takes 0.5 s. Without its text
  feature it leaves text out, silently.

## Decisions

## R1. The icon is a row of its own table, with its picture in it

**Decision**: table `shop_icons`, at most one row for a shop, with the picture as bytes.

**Rationale**: the settings, the icon and the history entry are then one transaction: all or nothing (FR-005, FR-007, disk
full). At most 300 KB for a shop, so the database does not grow. Pages read which icon there is without its bytes.

**Alternatives considered**: columns in `shops` (read whole on every page); a file on a disk as for receipts' photos (those are
many and are erased after 90 days; one file would need its own order of writing and clean-up).

## R2. One WebP of at most 288 by 288 pixels

**Decision**: the longest side is at most **288 pixels**: 96 points, the preview in the form and the largest place there is, at
three dots per point. A smaller picture keeps its size. Of a WebP without loss and one at quality 90, the smaller is
kept. If that is over 100 KB: quality 60, then 144 pixels at quality 60, which cannot be over it (83 KB as bare pixels).

**Rationale**: FR-009 and FR-010 hold for every picture, not only for likely ones. Drawn logos are smaller and exact without
loss; photos are six times smaller with it.

**Alternatives considered**: 512 pixels (twice the bytes, and no place shows it); several sizes (one is under 10 KB already).

## R3. Reading and writing pictures

**Decision**: `image` (present) reads PNG, JPEG and WebP. New: `webp` 0.3 writes, `avif-decode` 3 reads AVIF, `avif-parse` 2 tells
an AVIF's size before it is decoded, `moxcms` 0.8 turns a colour profile into sRGB. The last two are in the tree already
through the others. The kind is known by the first bytes, never by the name. In this order: size in pixels against 50
megapixels, decode the first frame, 8 bits a channel, profile to sRGB, turn upright, make small, encode.

- **Upright**: JPEG, PNG and WebP by `ImageDecoder::orientation`. For AVIF a reader of about 30 lines finds the `irot` and `imir`
  boxes; tried on three files made with `avifenc`.
- **Clean edges** (AS2-7): colours are multiplied by their opacity before the picture is made small and divided after, or the
  hidden colour of see-through pixels would bleed into the edge.
- **Nothing personal** (FR-011): the WebP is written from pixels alone, so no metadata can be in it.

**Rationale**: all of it builds inside our image without a system library and runs offline. Licences are MIT, Apache-2.0, BSD and
MPL-2.0 (`avif-parse`, used unchanged).

**Cost**: `rav1d`, the AV1 decoder, needs `nasm` to build on x86-64, which is what our image is built for. `Dockerfile` installs it
in the build stage; the image that runs does not get it. Seen on 2027-01-01 with the released image 0.4.0: GitHub built it for
linux/amd64, it is 174 MB (173,888,802 bytes, unpacked), and it starts and gives the shop's picture at `/favicon.svg`. An AVIF was
not uploaded to it.

**Alternatives considered**: `image`'s own AVIF reader (needs the C library dav1d on every machine); its own WebP writer (only
without loss); `zenwebp` and `zenavif` (AGPL); `mp4parse` for the turn (gives the mirror only through a raw pointer, and
`unsafe` is forbidden here); making the picture in the browser (the server holds the rules, constitution I).

## R4. An SVG is kept byte for byte and shown where it can do nothing

**Decision**: three locks. (1) Pages show it only in an `<img>`, where browsers run no script and load nothing. (2) Its own
address answers with `content-security-policy: default-src 'none'; style-src 'unsafe-inline'; img-src data:; sandbox`
and `x-content-type-options: nosniff`. (3) When it is saved, `resvg` must be able to draw it, with outside pictures refused.
A file that cannot be drawn is refused as "cannot be read".

**Rationale**: "SVG stays as is" and "nothing in it runs" both hold; cleaning the file would change it and is easy to get
wrong. `resvg` limits the nodes, so a drawing made to hang the server is refused. A picture inside a drawing is
measured before it is decoded, as an uploaded one is: 200 KB of SVG can hold a PNG that unpacks to gigabytes.

**Alternatives considered**: cleaning the SVG; turning it into a WebP for the site too (not sharp at every size, against the
owner's words).

## R5. Text in an SVG is refused

**Decision**: an SVG with a `text` or `foreignObject` element is refused: "This SVG has text that is not turned into shapes, so
each device would show it in another font. Turn it into shapes, or export it as PNG."

**Rationale**: an SVG does not hold its font. In an `<img>` it falls back to whatever the device has, so the owner's preview, the
customer's tablet and another computer would each show another logo, against AS4-5 and FR-017. Drawing programs turn text
into shapes on request. **This is a refusal the approved spec did not name; it is added there as an edge case.**

**Alternatives considered**: a font of ours for every text (never the logo's own); leaving the text out on the tablet (a wrong
logo in front of the customer).

**Added by the final review**: an SVG without a view box and without a width and a height is refused too. A browser draws it at a
size of its own and cuts the rest; `resvg` measures the drawing and shows it whole. Adding a view box would change the file.

## R6. The tablet gets a WebP, also of an SVG

**Decision**: when an SVG is saved, the server also keeps a drawing of it as WebP, made by `resvg` at 288 pixels. The app asks for
the icon at one address and always gets a WebP.

**Rationale**: the app needs no SVG library, and the picture is the one the server checked. 288 pixels are five dots per
point on the payment card.

**Alternatives considered**: an SVG library in the app (one more renderer with its own faults); drawing it at each request.

## R7. The address says which picture it is

**Decision**: `GET /shops/{shop}/icon/{version}`, for anyone, where `version` is the first 16 hex digits of the SHA-256 of the
picture. It answers `cache-control: private, max-age=31536000, immutable`. Any other version is a 404.
`security_headers` leaves an answer its own `cache-control` and content policy, and adds the site's where there is none.

**Rationale**: a page never asks again for a picture the browser has, and a changed one has another address, so it is shown at
once (FR-015). The sign-in page needs it before anyone is signed in; the spec allows it, since the name and icon are on
the sign outside. The address of a shop cannot be guessed.

**Alternatives considered**: `ETag` (asks the server on every page); the picture inside each page's data (sent every time);
the route outside the middleware (it would lose `nosniff` and the referrer rule).

## R8. One form, one save

**Decision**: `PATCH /shops/{shop}` gains `icon` (file), `icon_removed` and `icon_background`. A file wins over a removal. A
background without an icon is ignored. The server's refusals stand on `icon`. The browser checks only one thing itself, the
10 MB, with the limit and the sentence the server gave the page. The chosen picture is previewed from a `data:` address.
The JSON API does not change.

**Rationale**: FR-001 and FR-005, and the 413 that no code of ours can answer. Everything else is decided by the server.

**Alternatives considered**: an upload of its own, before saving (a picture kept that nobody saved, against AS1-6).

## R9. Heavy work stays off the path of sales and readings

**Decision**: the picture is made in `spawn_blocking`, one at a time for the server (a semaphore), before the transaction starts.
The transaction only writes the bytes.

**Rationale**: FR-014. SQLite has one writer; it must not wait for a decoder. One at a time keeps the memory under
about 450 MB whatever is sent.

## R10. What a page is told

**Decision**: each shop in `shops`, and `currentShop`, gain `icon: { url, background } | null`, from one small query without the
bytes. The sign-in page gets `shop: { name, icon } | null`, only when the server has exactly one shop.

**Rationale**: FR-016 and FR-022. The names of several shops are never sent to a guest (AS3-3, AS3-4).

## R11. The app keeps the icon with its other answers

**Decision**: `GET /catalogue` gains `shop_icon: { version, background } | null`. When the version is not the one kept, the app asks
`GET /shop-icon/{version}` and keeps version, background and picture as one more `Answer` of `ShopCache`. A changed background
alone needs no picture. `null` forgets the icon.

**Rationale**: FR-023 with what the app already has: kept offline, emptied by a new enrolment. Older apps ignore the new field,
so the lowest version the server accepts stays 5.

**Alternatives considered**: the picture inside the price list (100 KB with each one); a file of its own (one more thing to clean).

## R12. The disk is full

**Decision**: when the database says that the disk is full while the icon is written, the save is refused on `icon`: "The
picture could not be kept: the server's disk is full. The icon is as it was." The transaction has undone everything.

**Rationale**: the spec's edge case. A test makes the database full with `PRAGMA max_page_count`.

## R13. Wattlark's mark is one drawing in three files

**Decision**: `AppLogoIcon.tsx`, `public/favicon.svg` (with `favicon.ico` for old browsers) and `ic_launcher_foreground.xml` have the same
two paths, `#111111` on white, and take no colour from the highlight. A test compares the three. `Dockerfile` copies all of
`public/favicon.*`.

**Rationale**: FR-025. The three formats cannot share one file; a test is cheaper than a generator. Every QR
code has the mark in its middle too (the owner, 2026-12-25): `support/qr.rs` on the web, for payments and for a device to enrol, and
the launcher's own picture in the app.

## R14. Tests

**Decision**: every AC has a test named after it, written first. AVIF files cannot be made by our test tools, so small ones
made with `avifenc` are kept in `tests/fixtures/shop-icons/`. Other pictures are made by the tests. SC-001, SC-003 and SC-008 need a
person and are the owner's; SC-003 is judged on the 20 files of SC-002.
