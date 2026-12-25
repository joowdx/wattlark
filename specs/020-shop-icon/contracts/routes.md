# Contract: Routes, Props and Messages

## Site

| Route | Who | Change |
|---|---|---|
| `PATCH /shops/{shop}` | Owner; not while the history is broken | Takes three more fields, as a form with a file |
| `GET /shops/{shop}/icon/{version}` | Anyone | New: `shop_icons::show` |
| `GET /shops/{shop}/settings` | Owner | One more prop, `icon_limit` |
| `GET /login` | Anyone | One more prop, `shop` |

### Fields of `PATCH /shops/{shop}`

| Field | Value | Meaning |
|---|---|---|
| `icon` | a file, or empty | The new icon. Wins over `icon_removed` |
| `icon_removed` | `1`, or absent | Take the icon away |
| `icon_background` | `white`, `black`, `transparent`, or absent | Ignored when the shop has no icon after this save |

Without these fields the icon stays as it is. The JSON API's `PATCH /api/shops/{shop}` does not know them and does not change.

### `GET /shops/{shop}/icon/{version}`

| | |
|---|---|
| Body | `picture`, as it is stored |
| `content-type` | `image/webp` or `image/svg+xml` |
| `cache-control` | `private, max-age=31536000, immutable` |
| `content-security-policy` | `default-src 'none'; style-src 'unsafe-inline'; img-src data:; sandbox` |
| `x-content-type-options` | `nosniff` |

A version that is not the shop's present one, a shop without an icon and a shop that is not there: `404`, not to be kept.

Every other answer keeps `no-store` and the site's content policy. `security_headers` adds them only where an answer has none.

### Props

Types in [data-model.md](../data-model.md). `shops[].icon` and `currentShop.icon` on every page of the owner. A guest gets none of
them, only `shop` on the sign-in page.

### Refusals, on the field `icon`

| When | Words |
|---|---|
| Over 10 MB | This picture is over 10 MB. Export a smaller one. |
| Another kind | This kind of file cannot be used. Choose an SVG, PNG, JPEG, WebP or AVIF. |
| Damaged, cut short, or an SVG that cannot be drawn | This picture cannot be read. Try another file. |
| Over 50 megapixels, also a picture inside an SVG | This picture is over 50 megapixels. Export a smaller one. |
| SVG over 200 KB | This SVG is too heavy, usually because it has a photo in it. Export it as PNG instead. |
| SVG with text | This SVG has text that is not turned into shapes, so each device would show it in another font. Turn it into shapes, or export it as PNG. |
| SVG without a view box and without a width and a height | This SVG does not say how large it is, so a browser would cut it. Export it with a width and a height, or export it as PNG. |
| Disk full | The picture could not be kept: the server's disk is full. The icon is as it was. |

After a save: "Settings saved.", as today.

## Attendant API (`/api/attendant/v1`)

| Route | Who | Change |
|---|---|---|
| `GET /catalogue` | An attendant's session | One more field |
| `GET /shop-icon/{version}` | An attendant's session, of the shop of the device | New: `attendant::shop_icons::show` |

`GET /catalogue`:

```json
{ "items": [], "machines": [], "shop_icon": { "version": "9f2c41d07ab3e865", "background": "white" } }
```

`shop_icon` is `null` without an icon. `GET /shop-icon/{version}` answers `image/webp`: `app_picture` for an SVG, `picture` for the rest. Another
version is a `404`; the app then keeps what it has until the next price list. This feature does not raise the lowest app version accepted (6 since 017, 7 since 018).
