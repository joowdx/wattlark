# Quickstart: Checking the Shop's Icon

Words and sizes are in [contracts/web-ui.md](contracts/web-ui.md), routes and refusals in [contracts/routes.md](contracts/routes.md).

## Prepare

Use a separate data folder, never the shop's own `data/`, and not ports 8720, 8721 and 8730. `wattlark-check` in
`.claude/launch.json` runs on 8740 with `data/check`. Building on an x86-64 computer needs `nasm`.

```bash
npm install && npm run build
```

## Automated checks

```bash
cargo test f020
```

```bash
cargo test
```

```bash
cargo clippy --all-targets
```

```bash
npm run types && npm run lint && npm run format:check && npm test
```

```bash
npm run build && npm run check:offline && npm run check:bundle
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

```bash
docker build --platform linux/amd64 -t wattlark:check .
```

All pass, with nothing skipped. The image also has to answer `/favicon.svg`.

## By hand, on 8740

1. Turn the internet off, and leave the shop's network on. Setup › Shop, no icon: the field says so. Choose a photo: large and small appear, "Not saved yet.". Save. The icon is beside
   the shop's name here and on Status; Wattlark is at the foot of the panel.
2. Black, then Transparent: the preview follows at once; with Transparent it is on white too.
3. Choose a PDF and change the name, save: the sentence is beside the field, the name typed is still there, the old icon stays.
4. Log out: the sign-in page has the icon and the name on top, Wattlark at the foot.
5. Counter, a payment by GCash: the icon is on the card, and the code is as large as before.
6. Remove, save: every place is as before. Change history: added, changed, removed.
7. An enrolled tablet: open Sales, then a payment. Turn its Wi-Fi off, open another: the icon is there.

### Results, 2026-12-25

On 8740, with a made-up GCash method and, for step 7, the owner's tablet (SM-X133) with a separate check app.

| Step | Result |
|---|---|
| 1 | Right, except that the internet was not turned off: that part was not tried by hand. `npm run check:offline` passes |
| 2 | Right |
| 3 | Right. Until the refusal, the preview of the PDF is an empty square |
| 4 | Right |
| 5 | Right. The code is about 269 px wide with the icon and without it |
| 6 | Right. The history says "icon added", "icon background Black", "icon removed" |
| 7 | Right. The icon is on the card online, and offline after the app was started afresh. The check server was stopped in place of turning Wi-Fi off |

## The owner's checks

| | |
|---|---|
| SC-001 | Put your own logo on the site, timed from opening Setup: under 1 minute, without help |
| SC-003 | Compare 20 logos and photos with their originals at the size shown: no difference in at least 19 |
| SC-008 | Ask someone who has not seen the sign-in page whose software and whose shop it is |
