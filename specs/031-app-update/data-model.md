# Data Model: Update the app from the app

No table changes and no migration. `phones.app_version` (a code) stays as it is.

## Version

`major.minor.patch`; minor and patch are 0 to 99.

| | |
|---|---|
| Code | `major * 10000 + minor * 100 + patch` |
| Name of a code from 100 | `major.minor.patch` |
| Name of a code below 100 | The number itself, an app from before 0.4.0 |

The same rule is in Rust, in Kotlin and in Gradle, with the same examples (`tests/fixtures/app_versions.json`).

## Description of the app (`app.json`, in the image)

| Field | Rule |
|---|---|
| `version` | A version |
| `size` | Bytes; equal to the file's |
| `sha256` | 64 hexadecimal digits |
| `certificate` | SHA-256 of the signing certificate, 64 hexadecimal digits |
| `whats_new` | 1 to 5 lines, each 1 to 120 characters |

The server reads it once at start. When a rule is broken, there is no app on offer and the log says why.

## Newest release (cache)

| Key | Value | Kept for |
|---|---|---|
| `releases.asked` | A mark, set before asking | 24 hours |
| `releases.newest` | A version | 30 days, or until the next answer |

It is shown only while it is newer than the server.

## On the device (`update`, its own small store)

| Field | Meaning | Ends |
|---|---|---|
| `checked_at` | When the app last checked by itself | |
| `offer` | The last offer that had Install | When a check says otherwise, or it is installed |
| `later_until` | Later was tapped | After 24 hours, or with another version |
| `wanted` | The version for which the person went to allow installs | When going on, on Cancel, or after installing |

It is apart from the device's own store, so forgetting a server does not clear what `DisplayStore` keeps, and the
reverse. A time in the future counts as past. Enrolling at another server clears it.

## Verdict

From the installed code and the answer. The first row that fits:

| # | When | Verdict | Install |
|---|---|---|---|
| 1 | No answer, a server that is not the shop's, or an answer that is not understood | **Cannot check**, with the reason | No |
| 2 | The installed app is newer than the server | **Server is older** (AS2-5) | No |
| 3 | An app on offer: newer than installed, `supported` is true, same signing certificate | **Ready** | **Yes** |
| 4 | The same, but another signing certificate | **Needs help** | No |
| 5 | A newer app that is not supported, or a newer release is known | **Server first** (AS2-1) | No |
| 6 | Otherwise | **Up to date** | No |

Ready also names a newer release, if there is one (AS2-2). Only Ready brings the banner and the dot.

## Installing

```text
Ready ── Install ──▶ a sale is open? ──yes──▶ Sale open (back to it, or close)
                          │ no
                          ▼
              may install apps? ──no──▶ Allow installs ──comes back──┐
                          │ yes ◀────────────────────────────────────┘
                          ▼
                 ask the server again ──not Ready──▶ the new verdict
                          ▼
                 enough room? ──no──▶ Failed: how much is needed
                          ▼
                    Downloading ──Cancel──▶ Ready
                          │        └─broken off──▶ Failed: connection
                          ▼
                 checks of the file ──fail──▶ Failed: reason, file deleted
                          ▼
          a sale is open? · ask the server once more ──no──▶ as above, file deleted
                          ▼
              page still open? ──no──▶ Downloaded, waits for Install
                          ▼
                 Android's question ──No or failed──▶ Not updated, Install stays
                          ▼
                  the new version starts; file and store cleared
```

From every state the old app goes on as before (FR-015). A waiting file is checked again before it is used.

Reasons for Failed: no connection, damaged, not Wattlark, signed by someone else, not newer, too little room.
