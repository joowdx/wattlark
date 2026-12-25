# Contract: What Is Shown

The look is [mockups/brand.html](../mockups/brand.html). Where this file differs, this file counts.

## `ShopMark`

A square with rounded corners, on the background picked, that holds its place while the picture loads. The picture is whole and
centred, with 7% of the square free on each side. `alt=""`: the name stands beside it (FR-020). Without an icon it is Wattlark's
mark (`AppLogoIcon`).

| Place | Size in points | Corners |
|---|---|---|
| Setup › Shop, preview, large | 96 | 16 |
| Setup › Shop, preview, small | 36 | 8 |
| Setup › Shop, on the white of the payment card (Transparent only) | 56 in a white square of 96 | 12 |
| Sign-in, website and app | 64 | 16 |
| Payment card, Counter and tablet | 56 | 12 |
| Side panel | 36 | 8 |
| Menu of shops | 36 (the mock-up has 28) | 8 |
| App: account sheet | 40 | 10 |

So 96 is the largest place and 36 the smallest, and those two are the preview. If the picture cannot be loaded, the square stays
empty on its background and nothing moves.

## `MadeWith`

Wattlark's mark, 20 points, and "Wattlark". At the foot of the side panel and of the sign-in page, only when the shop shown has an
icon. In the narrow panel only the mark is seen, and the name is given to screen readers and as a tooltip.

## Setup › Shop

Above the shop's name, over the whole width.

| Part | Words |
|---|---|
| Label | Icon |
| Hint | SVG up to 200 KB, or PNG, JPEG, WebP or AVIF up to 10 MB. |
| No icon | No icon yet. Wattlark's is shown. |
| Icon saved | As it is shown, large and small. |
| Icon saved, Transparent | As it is shown, large and small, and on the payment card. |
| Chosen or removed, not saved | Not saved yet. |
| Buttons | "Choose a picture", or "Choose another" and "Remove" when there is an icon, saved or chosen |
| Second label, only with an icon | Icon background: White, Black, Transparent (a toggle group; one is always on) |
| Its hint | Seen where the picture is see-through, and beside one that is not square. |
| Its hint, Transparent | Nothing behind it: dark on the site, white on the payment card. |

- Choosing shows the picture at once, as `data:`, in the preview only. The side panel changes after saving.
- "Remove" on a picture only chosen goes back to the saved icon, or to none.
- A file over the limit is refused as soon as it is chosen, in the server's words. Every other refusal comes after saving, and
  what was typed stays, the chosen file too.
- The picture shown before a refusal the browser cannot preview (HEIC, PDF) is an empty square.

## Sign-in page

| Server has | Top | "The owner of …" | Foot |
|---|---|---|---|
| One shop with an icon | The icon and the shop's name | this shop | Wattlark's mark and name; "On the shop network only." |
| One shop without | Wattlark's mark and name, as today | the shop's name | As today |
| None or several | As today | the shops on this server | As today |

First-time setup and the error page keep Wattlark's mark and name.

## Payment card on the Counter

The icon, when there is one, centred above the shop's name. The code keeps its size.

## Attendant app

- Payment card: the icon above the shop's name. The code keeps its size: the card gets taller, and where the screen has no
  room for that, the icon stands beside the name instead.
- Account sheet: the icon beside the shop's name.
- Sign-in: as the website's, with "shop · device" or the device alone in place of "The owner of …".
- Transparent: on the dark of the app, and on the white of the payment card.
- A device just enrolled has no price list yet, so its first sign-in is as without an icon.
- Without an icon, or with one that cannot be read, every other screen is as today.

## Wattlark's mark

The Split lark: two shapes, the gap between them a bolt, `#111111` on white, the same in Green, Amber and Sky. Round, 28 points, on the
sign-in page; 36 with corners of 8 in the side panel; `favicon.svg` and `favicon.ico` in the browser tab; the launcher icon of the
app, inside the part no device cuts off.
