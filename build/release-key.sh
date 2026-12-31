#!/usr/bin/env bash
# Once, by the owner: gives GitHub the key that signs the app, so that a tag can release it (031
# contracts/release.md). Only a tag v*.*.* can use it. Nothing of the key is printed.
#
#   build/release-key.sh [keystore] [owner/repository]
#
# keystore: by default this computer's Android debug key, with which the shop's app was signed.
set -euo pipefail
cd "$(dirname "$0")/.."

keystore=${1:-$HOME/.android/debug.keystore}
repo=${2:-joowdx/wattlark}
[ -f "$keystore" ] || { echo "there is no $keystore" >&2; exit 1; }

# The debug key has a password that Android gives to everyone. Another key has its own.
export KEY_PASSWORD=android
alias=androiddebugkey
if ! keytool -list -keystore "$keystore" -storepass:env KEY_PASSWORD -alias "$alias" >/dev/null 2>&1; then
    read -r -p "Name of the key: " alias
    read -r -s -p "Its password: " KEY_PASSWORD
    echo
fi

certificate=$(keytool -exportcert -keystore "$keystore" -storepass:env KEY_PASSWORD -alias "$alias" 2>/dev/null |
    shasum -a 256 | cut -d' ' -f1)
if [ "$certificate" != "$(tr -d '[:space:]' <android/signing-certificate.sha256)" ]; then
    echo "This is not the key of the shop's devices. They would refuse every update signed with it." >&2
    exit 1
fi

gh api -X PUT "repos/$repo/environments/release" --silent --input - <<'JSON'
{"deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}
JSON
policies=repos/$repo/environments/release/deployment-branch-policies
allowed=$(gh api "$policies" --jq '.branch_policies[].name')
if ! grep -qxF 'v*.*.*' <<<"$allowed"; then
    gh api -X POST "$policies" --silent -f name='v*.*.*' -f type=tag
fi

secret() {
    gh secret set "$1" --repo "$repo" --env release
}
base64 <"$keystore" | tr -d '\n' | secret WATTLARK_KEYSTORE_BASE64
printf %s "$KEY_PASSWORD" | secret WATTLARK_KEYSTORE_PASSWORD
printf %s "$KEY_PASSWORD" | secret WATTLARK_KEY_PASSWORD
printf %s "$alias" | secret WATTLARK_KEY_ALIAS

echo "GitHub can now sign the app for a tag. Keep a copy of $keystore apart from this computer:"
echo "without it no device takes another update."
