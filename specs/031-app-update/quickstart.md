# Quickstart: checking the update

Contracts: [server](contracts/attendant-api.md), [app](contracts/app-ui.md), [website](contracts/owner-web.md),
[release](contracts/release.md).

## First, before building: the tablet

A small trial app, signed with the same key and with its own name, updates itself on the shop's tablet. It shows:

1. That Android's installer ends with Open, and that Open starts the new version.
2. What allowing installs does to the running app.
3. The Android version and processor of the tablet, and that its Wattlark is signed with the key of
   `data/android-signing.keystore`.

If 1 fails, research R8 names the other way. The trial app is removed afterwards.

## Tests

```bash
cargo test --test all f031
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

```bash
npm run types && npm test
```

| What | Holds |
|---|---|
| Every combination of older, equal and newer app, server and release, with yes, no, nothing and nonsense as the answer | SC-002 |
| The two addresses without token, with an old app, and with a broken audit chain | FR-002, FR-009 |
| The offer has nothing about the shop | FR-010 |
| The release list: a newer one, the same, an error, no internet, twice in a day, a restart | FR-010, AS3-3 |
| A download that is cut off, changed, too large, of another app, of another key, not newer | FR-012, FR-015 |
| A file that is checked, then replaced on the server before Install | AS2-3 |
| `build/app-package.sh` with a wrong key, version, or missing words | FR-019 |

## Twenty updates in a row (SC-003)

```bash
android/scripts/update-check.sh emulator-5554
```

On an emulator, never on a real device. Twenty versions one after the other, through the button. Some are cut off in the download,
some by No, some by closing the app. After each: the enrolment, PINs, sign-in and waiting records are the same.

## Selling during two downloads

Two devices download while a third records sales. The time for a sale stays within the limits of 010 and 013. About a
minute.

## On the shop's tablet

1. Install the first version with the button by cable, over the app that is there.
2. Give the server a newer app. The banner shows. Install; it takes under 3 minutes (SC-001).
3. Unplug the internet of the server and update once more (SC-004).
4. Let the server know of a newer release than itself. App update says Server first, with no Install (AS2-1).
5. Tap No on Android's question once. The old app goes on.

## The owner's checks

- Read the warning once and say what to do first (SC-005).
- Run `build/release-key.sh`.
- Register the app with Google before the check of 2027 comes (research R9). After it is active, repeat step 3.
