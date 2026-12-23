#!/usr/bin/env bash
# Sign a built "Burrow.app" with a Developer ID certificate, notarize it with Apple,
# staple the ticket and write a zip that Gatekeeper opens without warnings.
# See docs/macos-signing.md for the one-time setup.
#
# Usage: scripts/macos/sign-and-notarize.sh <path/to/Burrow.app | path/to/teams-macos.zip> [output.zip]
#   A zip is unpacked first. The output zip defaults to teams-macos.zip next to the .app.
#
# Signing (required):
#   MACOS_CODESIGN_IDENTITY   "Developer ID Application: Name (TEAMID)", or its SHA-1 hash.
#                             `security find-identity -v -p codesigning` lists them.
#   MACOS_KEYCHAIN            Optional keychain that holds the identity (CI imports one).
#
# Notarization, the first set that is complete wins:
#   MACOS_NOTARY_PROFILE                       profile from `xcrun notarytool store-credentials`
#   APPLE_API_KEY_PATH, APPLE_API_KEY_ID,      App Store Connect API key (.p8), best for CI
#     APPLE_API_ISSUER
#   APPLE_ID, APPLE_TEAM_ID, APPLE_APP_PASSWORD  Apple ID with an app-specific password
#   None set: the app is signed but not notarized, and the script says so.
#
#   SKIP_NOTARIZE=1           Sign only, even when credentials are set.
#
# Disk image (optional):
#   MACOS_DMG                 Also write a signed, notarized and stapled disk image here,
#                             with the app and an Applications shortcut (for first installs;
#                             the in-app updater uses the zip).
set -euo pipefail

repoRoot="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
entitlements="${MACOS_ENTITLEMENTS:-$repoRoot/scripts/macos/RustyTeams.entitlements}"

die() { echo "error: $*" >&2; exit 1; }
step() { printf '\n==> %s\n' "$*"; }

[ "$(uname -s)" = "Darwin" ] || die "this script runs on macOS only"
input="${1:-}"
[ -n "$input" ] || die "usage: $0 <path/to/Burrow.app | teams-macos.zip> [output.zip]"
[ -e "$input" ] || die "$input does not exist"
[ -n "${MACOS_CODESIGN_IDENTITY:-}" ] || die "MACOS_CODESIGN_IDENTITY is not set (see docs/macos-signing.md)"
[ -f "$entitlements" ] || die "entitlements not found: $entitlements"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

case "$input" in
  *.zip)
    ditto -x -k "$input" "$work/unpacked"
    app="$(find "$work/unpacked" -maxdepth 1 -name '*.app' -print -quit)"
    [ -n "$app" ] || die "no .app inside $input"
    output="${2:-$input}"
    ;;
  *.app | *.app/)
    app="$(cd "$input" && pwd)"
    output="${2:-$(dirname "$app")/teams-macos.zip}"
    ;;
  *) die "expected a .app or a .zip, got $input" ;;
esac
mkdir -p "$(dirname "$output")"
output="$(cd "$(dirname "$output")" && pwd)/$(basename "$output")"

keychainArgs=()
[ -n "${MACOS_KEYCHAIN:-}" ] && keychainArgs=(--keychain "$MACOS_KEYCHAIN")

security find-identity -v -p codesigning ${MACOS_KEYCHAIN:+"$MACOS_KEYCHAIN"} |
  grep -qF -- "$MACOS_CODESIGN_IDENTITY" ||
  die "identity \"$MACOS_CODESIGN_IDENTITY\" not found in the keychain"

sign() {
  codesign --force --options runtime --timestamp \
    --entitlements "$entitlements" \
    --sign "$MACOS_CODESIGN_IDENTITY" ${keychainArgs[@]+"${keychainArgs[@]}"} \
    "$1"
}

# Inside out: nested Mach-O files first, the bundle last. Today the bundle holds one
# binary, but a later dylib or helper must not ship unsigned.
step "Signing $(basename "$app") with $MACOS_CODESIGN_IDENTITY"
while IFS= read -r -d '' file; do
  if file -b "$file" | grep -q 'Mach-O'; then
    sign "$file"
  fi
done < <(find "$app/Contents" -type f \( -perm -u+x -o -name '*.dylib' -o -name '*.so' \) -print0)
sign "$app"

step "Verifying the signature"
codesign --verify --deep --strict --verbose=2 "$app"
codesign --display --verbose=2 "$app" 2>&1 | grep -E '^(Identifier|Authority|TeamIdentifier|Runtime Version|Timestamp)=' || true
codesign --display --entitlements - --xml "$app" >/dev/null

zip_app() { rm -f "$output"; ditto -c -k --keepParent "$app" "$output"; }

dmg=""
if [ -n "${MACOS_DMG:-}" ]; then
  mkdir -p "$(dirname "$MACOS_DMG")"
  dmg="$(cd "$(dirname "$MACOS_DMG")" && pwd)/$(basename "$MACOS_DMG")"
fi

# The disk image holds the (stapled) app and a shortcut to drag it onto.
make_dmg() {
  [ -n "$dmg" ] || return 0
  step "Building $(basename "$dmg")"
  local stage="$work/dmg"
  rm -rf "$stage" && mkdir -p "$stage"
  ditto "$app" "$stage/$(basename "$app")"
  ln -s /Applications "$stage/Applications"
  rm -f "$dmg"
  hdiutil create -quiet -volname "$(basename "$app" .app)" -srcfolder "$stage" -ov -format UDZO "$dmg"
  codesign --force --timestamp --sign "$MACOS_CODESIGN_IDENTITY" ${keychainArgs[@]+"${keychainArgs[@]}"} "$dmg"
}

# Submits a zip or disk image and waits; fails with Apple's log unless it is accepted.
notarize() {
  local result
  result="$work/notary-$(basename "$1").json"
  # --wait returns once Apple decides; the status, not the exit code, says whether it passed.
  xcrun notarytool submit "$1" "${notaryArgs[@]}" --wait --output-format json | tee "$result"
  echo
  local status submission
  status="$(plutil -extract status raw -o - "$result" 2>/dev/null || true)"
  submission="$(plutil -extract id raw -o - "$result" 2>/dev/null || true)"
  if [ "$status" != "Accepted" ]; then
    echo "error: notarization of $(basename "$1") finished with status '${status:-unknown}'" >&2
    if [ -n "$submission" ]; then
      echo "Apple's log for submission $submission:" >&2
      xcrun notarytool log "$submission" "${notaryArgs[@]}" >&2 || true
    fi
    exit 1
  fi
}

notaryArgs=()
if [ -n "${MACOS_NOTARY_PROFILE:-}" ]; then
  notaryArgs=(--keychain-profile "$MACOS_NOTARY_PROFILE")
  [ -n "${MACOS_KEYCHAIN:-}" ] && notaryArgs+=(--keychain "$MACOS_KEYCHAIN")
elif [ -n "${APPLE_API_KEY_PATH:-}" ] && [ -n "${APPLE_API_KEY_ID:-}" ] && [ -n "${APPLE_API_ISSUER:-}" ]; then
  [ -f "$APPLE_API_KEY_PATH" ] || die "APPLE_API_KEY_PATH does not exist: $APPLE_API_KEY_PATH"
  notaryArgs=(--key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER")
elif [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ] && [ -n "${APPLE_APP_PASSWORD:-}" ]; then
  notaryArgs=(--apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" --password "$APPLE_APP_PASSWORD")
fi

if [ "${SKIP_NOTARIZE:-0}" = "1" ] || [ "${#notaryArgs[@]}" -eq 0 ]; then
  zip_app
  make_dmg
  echo
  echo "warning: signed but NOT notarized. Gatekeeper will block it on other Macs." >&2
  echo "         Set notary credentials (see docs/macos-signing.md) to notarize." >&2
  echo "$output"
  [ -z "$dmg" ] || echo "$dmg"
  exit 0
fi

step "Submitting to Apple's notary service (usually 1-10 minutes)"
zip_app
notarize "$output"

step "Stapling the ticket"
xcrun stapler staple "$app"
xcrun stapler validate "$app"

step "Checking Gatekeeper"
spctl --assess --type execute --verbose=4 "$app"

# Zip again so the published zip carries the stapled ticket and opens offline.
zip_app

if [ -n "$dmg" ]; then
  make_dmg
  step "Notarizing $(basename "$dmg")"
  notarize "$dmg"
  xcrun stapler staple "$dmg"
  xcrun stapler validate "$dmg"
  spctl --assess --type open --context context:primary-signature --verbose=4 "$dmg"
fi

step "Done"
shasum -a 256 "$output" ${dmg:+"$dmg"}
