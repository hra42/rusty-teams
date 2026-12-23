#!/usr/bin/env bash
# CI helper: import a Developer ID certificate (.p12, base64) into a temporary keychain
# and print the keychain path, for scripts/macos/sign-and-notarize.sh.
#
#   MACOS_CERTIFICATE_P12_BASE64   base64 of the exported .p12 (certificate and private key)
#   MACOS_CERTIFICATE_PASSWORD     password chosen when exporting the .p12
#
# Usage: keychain="$(scripts/macos/import-certificate.sh)"
# On GitHub Actions the keychain lives in $RUNNER_TEMP and goes away with the runner.
set -euo pipefail

: "${MACOS_CERTIFICATE_P12_BASE64:?MACOS_CERTIFICATE_P12_BASE64 is not set}"
: "${MACOS_CERTIFICATE_PASSWORD:?MACOS_CERTIFICATE_PASSWORD is not set}"

directory="${RUNNER_TEMP:-$(mktemp -d)}"
keychain="$directory/burrow-signing.keychain-db"
keychainPassword="$(openssl rand -base64 24)"
certificate="$directory/burrow-signing.p12"
trap 'rm -f "$certificate"' EXIT

printf '%s' "$MACOS_CERTIFICATE_P12_BASE64" | base64 --decode > "$certificate"
security create-keychain -p "$keychainPassword" "$keychain" >&2
security set-keychain-settings -lut 21600 "$keychain" >&2
security unlock-keychain -p "$keychainPassword" "$keychain" >&2
security import "$certificate" -k "$keychain" -P "$MACOS_CERTIFICATE_PASSWORD" \
  -T /usr/bin/codesign -T /usr/bin/security >&2
# Lets codesign use the key without a UI prompt.
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$keychainPassword" "$keychain" >/dev/null
# codesign looks the identity up in the search list, so add ours to it.
existing=()
while IFS= read -r line; do
  line="${line#"${line%%[![:space:]]*}"}"
  existing+=("${line//\"/}")
done < <(security list-keychains -d user)
security list-keychains -d user -s "$keychain" "${existing[@]}" >&2

security find-identity -v -p codesigning "$keychain" >&2
echo "$keychain"
