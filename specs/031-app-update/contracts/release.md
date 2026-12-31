# Contract: a release

## What the owner does

1. Once: run `build/release-key.sh`. It stores the signing key as secrets of the GitHub environment `release`.
2. For each release: the version in `Cargo.toml`, the words in `android/whats-new/<version>.txt`, then the tag `v<version>`.

## What a tag does

| Job | Fails when |
|---|---|
| app | A test or lint fails; the words are missing; a secret is missing; the file is not signed with the certificate in `android/signing-certificate.sha256`; its version is not that of `Cargo.toml` and the tag; its code is not higher than that of the last tag; it has x86 parts; it is over 200 MB |
| image | As today; also when the folder in the image does not match the app |
| release | The GitHub Release cannot be made |

Each needs the one before. `latest` moves only after the app is good. The key is written to a temporary file and removed,
also after a failure, and never printed.

A push to `master` builds `edge` without an app and needs no key.

## The folder

`build/app/` (ignored by git, except an empty marker): `wattlark.apk` and `app.json` (data-model). Made by
`build/app-package.sh`, in the workflow and on the owner's computer. `Dockerfile` and `build/package.sh` copy it.

| Setting | Default | |
|---|---|---|
| `WATTLARK_APP` | `app`, where the image and the package have it; `build/app` for a server from the checkout | Folder with the app |
