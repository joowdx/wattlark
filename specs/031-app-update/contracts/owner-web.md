# Contract: Devices on the website

Fields added to the page:

| Field | |
|---|---|
| `phones[].app_name` | `0.4.0`, or `14` for an app from before 0.4.0; null when never heard |
| `phones[].update_ready` | The server's app is newer, is supported, and the device is enrolled and not turned off |
| `newest_release` | A version newer than the server, or null |
| `server_version` | The server's own |

- Each device shows `App 0.4.0`. With an update there is a second badge, `Update ready`.
- With a newer release, one line on top (shadcn Alert): `Wattlark 0.5.0 is out. Update the server first, then the devices.`
- Without one there is no line and no error.
- The page reads what is known. It never asks the internet itself.
