# Data Model: The Shop's Own Icon

## `ShopIcon` (new table `shop_icons`)

At most one row for a shop. No row: the shop has no icon.

| Field | Kind | Rule |
|---|---|---|
| `id` | UUIDv7 | Primary key |
| `shop_id` | UUID | Unique; references `shops` |
| `kind` | `svg` or `webp` | What `picture` is |
| `background` | `white`, `black` or `transparent` | `white` until the owner picks another (FR-024) |
| `picture` | bytes | What the site shows. SVG: as uploaded, at most 204,800 bytes. WebP: made by the server, at most 102,400 bytes, no side over 288 pixels |
| `app_picture` | bytes or none | For an SVG only: the WebP the tablet shows, at most 102,400 bytes |
| `version` | 16 hex digits | Start of the SHA-256 of `picture`; part of its address |
| `set_ms` | integer | When this picture was set, by the server's clock |

A new migration, `2026_12_25_000014_create_shop_icons_table.rs`; no existing table changes. SQL that PostgreSQL also takes
(`BLOB` by the framework's own name for bytes).

What is **not** kept: the uploaded file, its name, its size, anything it said about itself.

## Changes

| From | What is saved | To | `icon` in the history | `icon_background` in the history |
|---|---|---|---|---|
| None | a picture | An icon, on the background sent, else White | `added` | when it is not White |
| Icon | another picture | The new one; the background sent, else as it was | `changed` | when it changed |
| Icon | the same picture (same `version`) | As it was | not said | when it changed |
| Icon | only a background | The same picture on it | not said | when it changed |
| Icon | removed | None; the background is forgotten | `removed` | not said |
| None | removed, or only a background | None | not said | not said |

These are fields in the entry `shop` / `update` that saving the settings writes already. The history shows them as "icon added"
and "icon background Black".

## A picture as it arrives

Checked in this order; the first that fails is the answer. Words in [contracts/routes.md](contracts/routes.md).

1. At most 10 MB.
2. Its first bytes say PNG, JPEG, WebP or AVIF, or it is XML whose root is `svg`.
3. An SVG: at most 200 KB; no `text` or `foreignObject`; no picture inside it over 50 megapixels; it can be drawn.
4. Any other: at most 50 megapixels, by what the file says before it is decoded; it can be decoded.

## What a page is told

```ts
type ShopIcon = { url: string; background: 'white' | 'black' | 'transparent' };

ShopSummary.icon: ShopIcon | null; // in `shops` and `currentShop`
Login.shop: { name: string; icon: ShopIcon | null } | null; // null unless there is exactly one shop
ShopsSettings.icon_limit: { bytes: number; message: string };
```

## What the app keeps

`Answer.Icon`, name `shop_icon`: `{ version, background, picture }`, the picture as base64 of the WebP. Emptied with the rest at a new
enrolment.
