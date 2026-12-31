# Research: Update the app from the app

## What is there

- The server refuses an app below `MIN_APP_VERSION` (14) with 426, in `supported_app`. Every good answer carries
  `x-wattlark-api: 1`; an app does not trust an answer without it. An unknown address answers 404 without that header.
- Every contact stores the version of the app on the device (`phones.app_version`). Devices shows it as `App 14`.
- The app is version code 14, name 0.1.0, whatever the server's version is. It is signed with the debug key of the owner's
  computer; `data/android-signing.keystore` is a copy of it.
- A release is a tag `v*`. One job builds the image and pushes it. There is no app in it, and no GitHub Release exists.
- The built app has 88.7 MB. About 35 MB of that are parts for x86 processors, which no shop device has.

## R1. The image carries the app

**Decision**: A folder with two files, the app (`wattlark.apk`) and its description (`app.json`: version, size, SHA-256,
certificate, what is new). The image has it at `/app/app`; the setting `WATTLARK_APP` names it. The server reads the
description once at start. With no folder, a broken description, or a file of another size, it logs why and offers no app.

**Rationale**: The app and the server that belong together cannot come apart (FR-008), and a shop without internet has both
(SC-004). The file is outside `data/`, so backups do not grow.

**Alternatives considered**: *The server downloads the app from GitHub*: needs internet. *Inside the program*: 55 MB in
memory and in every build. *In `data/`*: an old app could stay after an update of the server.

## R2. One version number

**Decision**: `Cargo.toml` is the only place with a version. Gradle reads it: name `0.4.0`, code
`major * 10000 + minor * 100 + patch`, so 400. Minor and patch stay below 100. The first release with this is 0.4.0, and
400 is more than 14.

A code below 100 is an app from before this feature. Devices goes on showing it as `App 14`.

**Rationale**: FR-018. Android compares codes only, and the rule is the one that Bastion uses.

**Alternatives considered**: *Two numbers kept equal by a check*: one more thing to forget. *The number of commits*: says
nothing to people.

## R3. What the server supports

**Decision**: A server supports an app from `MIN_APP_VERSION` up to its own version. One function decides it, and
`supported_app` uses the same lower limit. The answer has `supported: true` only for an app it has and supports.

**Rationale**: A server cannot know what a later app will ask of it, so later is never a yes (FR-006). It is one rule
without a table to maintain.

**Alternatives considered**: *The app declares the oldest server it works with*: the old app would have to read that from an
app it does not have yet. *The release list says it*: needs internet.

`supported_app` does not begin to refuse an app that is newer than the server. That would stop a shop from selling after its
server is put back (AS2-5); the page tells it instead.

## R4. Two addresses, open without sign-in

**Decision**: `GET /api/attendant/v1/app` answers what is on offer, and `GET /api/attendant/v1/app/{version}` gives the
file. Both stand outside `supported_app` and outside sign-in, but send `x-wattlark-api`. That header moves to its own small
middleware, `api_version`; `supported_app` then only refuses. A version other than the one on offer is 404, and no part of
a file's path comes from the caller.

**Rationale**: A refused app must get in (FR-002), and at enrolment a device has no token yet. The app is public already,
in the public image, and the answer says nothing about the shop.

A server from before this feature answers 404 without the header. The app reads that as "cannot say" (AS2-4), as today.

**Alternatives considered**: *Behind the device's token*: does not work at enrolment. *More fields in the contact answer*:
a refused app never gets that answer.

## R5. The check

**Decision**: The app asks for the offer:

- by itself, at a contact with the server, when the last check was more than 24 hours ago (FR-003);
- when someone opens App update, or taps Check for updates;
- after Install is tapped, before the download;
- once more after the download, right before Android is asked (AS2-3). The offer must be the same file, and supported.

One pure function takes the installed version and the answer, and gives one verdict (data-model "Verdict"). Anything that is
not a clear yes gives a verdict without Install.

A stored time that lies in the future counts as past, so a wrong clock delays nothing. Versions decide what is newer, never
times.

**Rationale**: One function can be tested with every combination (SC-002), and no screen decides for itself.

**After an update of the server** the banner can take up to 24 hours. The page and the yellow bar ask at once.

## R6. The download

**Decision**: Through the pinned connection that the app has, with its own longer time limits, into the app's private
folder. The SHA-256 is worked out on the way. One download at a time, kept by the app and not by the page, so selling goes
on (FR-016). It stops on Cancel. A failed or stopped download is deleted, and the next one starts from the beginning.

Before it starts, the app needs free room of three times the size: the file, Android's copy, and the installed app. More
than 200 MB is refused.

**Rationale**: About 55 MB over the shop's Wi-Fi should take well under a minute; quickstart measures it. Going on from the middle would add a stored state for
little.

The server streams the file with the framework's `File`. The limit of 30 seconds ends when the answer begins, so a slow
network is not cut off. That selling keeps its limits during two downloads is measured (quickstart).

**Alternatives considered**: *Android's DownloadManager*: does not know the shop's certificate. *Continue a part*: see above;
the server can already do it, if it is ever needed.

## R7. Checks before installing

**Decision**: Whole (SHA-256 and size), `app.wattlark.attendant`, signed with the certificate of the installed app, and a
higher code. A failed check deletes the file and says why (FR-012).

The offer also names its certificate. When that differs from the installed app's, the page says before any download that
this device needs help from whoever installs Wattlark. It never says to remove the app.

Reading the certificate of a file asks Android for both its new and its old form, because Android 9, 10 and early 13 fill
the new one only then. Bastion found this out.

## R8. Android's installer shows the question

**Decision**: The app hands the file to Android's own installer (`ACTION_VIEW` with a `FileProvider` that shares only the update
folder). It needs the permission `REQUEST_INSTALL_PACKAGES`.

- When Android does not let Wattlark install yet, the app says what to allow and opens that one setting (AS1-6). This comes
  **before** the download, because Android 11 and later may close the app when it is allowed. The app keeps which
  version was wanted and goes on with it, also after being closed.
- Android's question opens only while App update is on the screen. Otherwise the page keeps Install, and the
  file waits (FR-004).
- When the app comes back and is still the old version, the page says that it was not updated, and Install stays.
- At the first start of the new version the file and the kept state are deleted.

**Rationale**: Android's installer ends with **Open**, so the person is back in the new app with one tap (AS1-2). With a
`PackageInstaller` session, as in Bastion, Android closes the app and shows nothing. Since Android 10 an app cannot open
itself from the background. Bastion does not have this problem, because it owns the device.

What this gives up is a reason from Android when it fails. The app has checked the usual reasons itself, and Android shows
the others.

**Risk**: This is known behaviour, not something the documents promise. So it is proven on the shop's tablet before anything
else is built (plan, step 1). If Open is missing there, the session is used, with a notification that opens the app.

**Tried** with a small app of its own on emulators of Android 11, 14 and 17: each ends with Open, and Open starts the new
version with its data kept. Android 11 closes the running app when it is allowed to install
(`REQUEST_INSTALL_PACKAGES changed`); 14 and 17 do not. So what was wanted has to survive that. The shop's tablet comes with
T042.

**Alternatives considered**: *Install without a question* (`USER_ACTION_NOT_REQUIRED`, Android 12 and later): the app would still
close without coming back.

## R9. Google's developer check in 2027

**Finding**: Since 30 September 2026, certified Android devices in Brazil, Indonesia, Singapore and Thailand install or update
an app only when its developer has registered it with Google. In 2027 this comes to all countries; Google gives no month.
Installing by cable (adb) stays free of it. Sources:
[overview](https://developer.android.com/developer-verification),
[questions](https://developer.android.com/developer-verification/guides/faq),
[limited distribution](https://developer.android.com/developer-verification/guides/limited-distribution).

**Effect**: Once it reaches the shop, a tap on Install fails for an app that is not registered. The old app goes on, and the
cable still works.

**Decision**: The owner registers `app.wattlark.attendant` with the signing key before it reaches them. A limited account is
free, needs no ID, and covers up to 50 devices. This does not hold up the feature. The page does not explain Google's
refusal; Android does.

**Not stated by Google**: whether a debug key can be registered, and whether a device without internet can pass the check.
The second touches SC-004, so quickstart tests it on a tablet once the check is active. Changing the key later would mean
installing the app anew on every device, so if the key is refused, the owner has to know before more shops use Wattlark.

## R10. A release is one thing

**Decision**: On a tag, three jobs, each after the one before:

1. **app**: tests, lint, build, sign, check. The check reads the finished file: version and code from `Cargo.toml`, the
   certificate named in the repository, a code higher than the release before, no x86 parts, and words for "what is new".
2. **image**: as today, with the app in it.
3. **release**: a GitHub Release with the words, the app and its SHA-256.

A job that fails stops the later ones, so nothing half-made is published (FR-019).

A push to `master` builds the `edge` image without an app. Such a server says that it has none. For trying things,
`build/app-package.sh` makes the same folder on the owner's computer.

**Words for what is new**: `android/whats-new/<version>.txt`, one to five lines for the people in the shop. Without that
file a release fails.

**The key**: the secrets of a GitHub environment `release` that only tags `v*` can use. `build/release-key.sh` puts them
there from the owner's computer. The owner runs it.

**Smaller file**: the release build leaves out the x86 parts, about 55 MB instead of 89.

**Alternatives considered**: *A new key only for releases*: every device would need its app removed first, and with it its
waiting records.

## R11. Knowing of a newer release

**Decision**: Once an hour a tick looks whether the last question was over 24 hours ago. Then it reads
`https://api.github.com/repos/joowdx/wattlark/releases/latest`: 10 seconds at most, no redirects, no words about the shop,
the framework's own name as the caller. It keeps the version in the cache. The mark "asked" is set before asking, so a
failure or a restart does not ask again that day.

What is kept counts only while it is newer than the server itself. A failure writes one line in the log and shows nowhere
(AS3-3).

**Rationale**: FR-010. The cache is in the database and may be lost without harm, so no migration is needed.

**Alternatives considered**: *The image registry*: names versions, not what is new. *A setting to turn it off*: nobody asked for
it.

## R12. Where it goes in the app

**Decision**: App update lies over everything, next to the bar's sheet, and not in the navigation. The navigation
follows the state of the device and would close it at sign-in and on the lock. It shows nothing of the shop, so it may stand
over the lock. Settings is a page over the tabs, like a sale, because it needs a sign-in.

At enrolment the page uses the address from the scanned code. That server is the only one known then.

**An unfinished sale**: `unfinishedSale` in the container covers Sell. What is picked in Add to order counts too, so that
gets the same mark. Both keep the banner away and stop Install (FR-013).

## R13. What the owner sees

**Decision**: Devices gets the name of each version, `Update ready` where the server's app is newer, and one line on top when
a newer release is known. Whether an update is ready is worked out when the page opens and is not stored.
