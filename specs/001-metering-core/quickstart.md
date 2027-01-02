# Quickstart: Metering Core

How to run the server and prove each user story on the bench plug. Endpoint shapes are in
[contracts/http-api.md](contracts/http-api.md); tables in [data-model.md](data-model.md).

## Prerequisites

- Rust 1.100+ (`cargo --version`).
- The server machine on the same LAN as the plug (macOS: allow Local Network for the terminal).
- **Stop the lab dashboard** (`python3 lab.py dashboard`) for any plug the server will poll: only
  one poller per plug.
- The TP-Link account login and password, typed into the API, never into a file.

## 0. Spike (first task)

```bash
cargo run -p wattlark-drivers --example probe -- 192.168.1.50
```

Prompts for login and password. Expected: discovery lists the plug with its MAC; then 10 lines of
`W V A relay on_time` once a second; then the median time for one poll (must be well under 1 s).

## 1. First run and owner setup

```bash
cargo run -p wattlark-server
```

First start creates `data/master.key` (0600), listens on `SERVER_HOST:SERVER_PORT`
(`0.0.0.0:8720`) and prints `SETUP CODE: XXXX-XXXX` to standard error. From any machine on the
network, with the server's IP address and that code:

```bash
curl -c jar -X POST 'http://<server-ip>:8720/api/setup' -H 'content-type: application/json' -d '{"setup_code":"<the code>","username":"owner","password":"<choose one>"}'
```

Setup is now closed to every machine, and the next start prints no code.

## 2. US1 — register and record

1. `POST /api/shops` `{name, time_zone: "Asia/Manila"}`.
2. `POST /api/shops/{id}/machines` `{name: "Washer 1", kind: "washer"}`.
3. `POST /api/shops/{id}/accounts` `{vendor: "tplink", login, password}`.
4. `POST /api/shops/{id}/scan` `{account_id}` → the plug with its MAC.
5. `POST /api/shops/{id}/devices` `{mac, driver: "tapo.p110m", account_id, machine_id}`.

Expected: within 10 s `GET /api/shops/{id}/status` shows "Washer 1" `recording` with readings
≤ 2 s old; `GET /api/shops/{id}/accounts` shows no password. Registering the same MAC again → 409.

**Found on 2027-01-02, with 0.4.1 and the bench P110M**: SC-006 passes. From the empty shop to the first reading took
2 min 1 s, through the web pages.

## 3. US2 — provoke each cause

| Do this | Expect in `GET /api/events?shop_id=…` |
|---|---|
| Unplug the plug 60 s, plug back in | one `gap` with cause `plug_restarted` |
| Turn the plug's Wi-Fi off (move it out of range) | open `gap`, cause `plug_unreachable` |
| Disconnect the server's network 30 s | `gap`, cause `server_offline` |
| Stop the server 5 min, start it | `gap`, cause `server_stopped` for every enabled plug |
| Change the password in the Tapo app | `gap`, cause `auth_failed`; account `needs_password` |
| Press the plug's button (relay off), press again | `relay_off` event with start and end |

## 4. US3 — status and history

`GET /api/shops/{id}/status` and `GET /api/shops/{id}/live` (SSE) with the plug recording and with
it unplugged; `POST /api/devices/{id}/disable` → status `disabled` and a `device_disabled` event
naming the owner.

## 5. US4 — address change

Change the plug's reserved address on the router and reboot the plug. Expected: recording resumes
within 2 minutes; an `address_changed` event shows old → new IP.

## Automated checks

```bash
cargo test --workspace
```

Every acceptance ID (`us1_as1` … `us4_as2`) has a test of that name; supervisor tests use the fake
driver, so no plug is needed. `GET /api/audit/verify` must return `ok: true`.
