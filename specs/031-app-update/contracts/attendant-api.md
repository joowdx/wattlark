# Contract: the app's server addresses

Both are open: no device token, no sign-in, and any `X-Wattlark-App`, also none. Both send `x-wattlark-api: 1` and
`x-wattlark-now`. They work while the audit chain is broken, because they record nothing.

While the server has no owner, both answer 403 `not_set_up` (023 AS3-4). The app then says that it cannot check.

## GET /api/attendant/v1/app

```json
{
  "server": { "version": "0.4.0", "code": 400 },
  "offer": {
    "version": "0.4.0",
    "code": 400,
    "supported": true,
    "size": 57671680,
    "sha256": "…",
    "certificate": "…",
    "whats_new": ["Orders are given back whole or in parts."]
  },
  "newest_release": { "version": "0.5.0", "code": 500 }
}
```

- `offer` is null when the server has no app.
- `supported` is true when the code is between `MIN_APP_VERSION` and the server's own.
- `newest_release` is null when none is known, or when it is not newer than the server.
- Sent with `cache-control: no-store`.
- Nothing about the shop, its devices or its people is in it.

The app treats a missing or unknown field in `server` or `offer` as an answer it does not understand, except new fields that
it does not know, which it skips.

## GET /api/attendant/v1/app/{version}

The file of the version on offer (`0.4.0`), as `application/vnd.android.package-archive`, with `content-length`. It takes
range requests. Any other version, or no app: 404.

## An older server

It answers `GET /api/attendant/v1/app` with 404, and sends `x-wattlark-api: 1` with it. A 404 on this address always means a
server that is too old. The app says that this server cannot say what it supports, and offers nothing.

## Unchanged

426 `app_outdated` for an app below `MIN_APP_VERSION`, on every other address. `MIN_APP_VERSION` stays 14.
