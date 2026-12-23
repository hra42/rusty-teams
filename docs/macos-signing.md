# Signing and notarizing the macOS app

A `.app` that is only ad-hoc signed opens on the Mac that built it. On any other Mac,
Gatekeeper blocks it ("Apple could not verify..."). To hand the app to other people it must be
signed with a **Developer ID Application** certificate and **notarized** by Apple.

`scripts/macos/sign-and-notarize.sh` does both, staples the ticket and writes the zip.
`scripts/build-macos.sh` calls it when `MACOS_CODESIGN_IDENTITY` is set.

## One-time setup

1. Join the [Apple Developer Program](https://developer.apple.com/programs/) (paid, individual or organization).
2. Create the certificate: Xcode > Settings > Accounts > Manage Certificates > **+** >
   *Developer ID Application*. Only the Account Holder can create it. Check that it is there:

   ```sh
   security find-identity -v -p codesigning
   # 1) 0123ABCD... "Developer ID Application: Your Name (TEAMID)"
   ```

3. Store notary credentials once. Either an Apple ID with an
   [app-specific password](https://support.apple.com/102654):

   ```sh
   xcrun notarytool store-credentials burrow \
     --apple-id you@example.com --team-id TEAMID
   ```

   or an App Store Connect API key (Users and Access > Integrations > Team Keys, role *Developer*):

   ```sh
   xcrun notarytool store-credentials burrow \
     --key ~/AuthKey_ABC123.p8 --key-id ABC123 --issuer 00000000-0000-0000-0000-000000000000
   ```

4. Optional: pick your own bundle id, so your build does not share permissions (camera,
   microphone, screen) and settings with upstream's app: the default is `com.hra42.burrow`; override with `export MACOS_BUNDLE_ID=…`.
   Keep it the same from release to release, or users are asked for the permissions again.

## Build, sign and notarize

```sh
export MACOS_CODESIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)"
export MACOS_NOTARY_PROFILE=burrow
scripts/build-macos.sh crates/app teams
# -> target/aarch64-apple-darwin/release/teams-macos.zip  (the in-app updater installs this)
# -> target/aarch64-apple-darwin/release/teams-macos.dmg  (for first installs)
```

A signed build bakes in the release tag `v<version from Cargo.toml>`, which the in-app updater
compares against your releases. Set `TEAMS_RELEASE_TAG` to override it, and `MACOS_DMG` to move
the disk image.

Intel Macs: add `MACOS_TARGET=x86_64-apple-darwin`.

To sign an app that is already built, such as a CI artifact:

```sh
scripts/macos/sign-and-notarize.sh path/to/teams-macos.zip
```

The script:

1. Signs every Mach-O file in the bundle, then the bundle itself, with the hardened runtime,
   a secure timestamp and `scripts/macos/RustyTeams.entitlements`.
2. Verifies the signature.
3. Uploads the zip to Apple and waits, usually 1 to 10 minutes. If Apple rejects it, the
   script prints Apple's log and exits with an error.
4. Staples the ticket to the app, so it also opens offline, and checks it with Gatekeeper (`spctl`).
5. Zips the stapled app again.
6. With `MACOS_DMG` set (`build-macos.sh` sets it): builds a disk image with the app and an
   Applications shortcut, signs it, notarizes and staples it.
7. Prints the SHA-256 of the zip and the disk image.

`SKIP_NOTARIZE=1` signs only. That is enough to test the signature, but not for distribution.

## Publishing a release

The app updates itself from this repository's GitHub releases
(`crates/app-base/src/release_feed.rs`, `RELEASES_URL`):

1. Bump `version` in the root `Cargo.toml` if needed. The tag must be newer than the version
   users run, and plain (`v0.10.2`); a tag with `-` is a pre-release, offered only to
   pre-release builds.
2. Build, sign and notarize as above, or push the tag and let CI do it.
3. Create the release `v<version>` with two assets:
   - `burrow-<version>-macos-arm64.zip`: the updater looks for this name ending. GitHub
     records its SHA-256, which the updater checks.
   - `burrow-<version>-macos-arm64.dmg`: for people installing for the first time.

   ```sh
   v=0.10.2; d=target/aarch64-apple-darwin/release
   cp $d/teams-macos.zip burrow-$v-macos-arm64.zip; cp $d/teams-macos.dmg burrow-$v-macos-arm64.dmg
   gh release create v$v burrow-$v-macos-arm64.zip burrow-$v-macos-arm64.dmg --generate-notes
   ```

Within 6 hours (or at once with Burrow > Check for Updates), running copies offer the update.
Before replacing anything, the app checks that the download matches GitHub's SHA-256, is
notarized, and is signed by the same team with the same bundle id. It then copies the new app
over the old one with `rsync` and relaunches. A copy it cannot write (run from the disk image,
or from a folder the user cannot write) opens the release page instead.

## GitHub Actions

`.github/workflows/build.yml` signs and notarizes the macOS release when these repository
secrets exist. Without them it builds an ad-hoc signed app, as before.

| Secret | Value |
|---|---|
| `MACOS_CERTIFICATE_P12_BASE64` | Keychain Access > the Developer ID certificate *with its private key* > Export as `.p12`, then `base64 -i cert.p12 \| pbcopy` |
| `MACOS_CERTIFICATE_PASSWORD` | Password chosen for the `.p12` |
| `MACOS_CODESIGN_IDENTITY` | `Developer ID Application: Your Name (TEAMID)` |
| `APPLE_API_KEY_P8` | Content of the `AuthKey_*.p8` file |
| `APPLE_API_KEY_ID` | Key ID |
| `APPLE_API_ISSUER` | Issuer ID |

Optional repository variable `MACOS_BUNDLE_ID` sets the bundle id.

`scripts/macos/import-certificate.sh` puts the certificate in a temporary keychain on the
runner. The `.p12` and the `.p8` are written to the runner's temp folder only.

## Troubleshooting

| Symptom | Fix |
|---|---|
| `identity ... not found in the keychain` | The certificate or its private key is missing. Export it with the key from the Mac that created it. |
| Notarization `Invalid` | Read the printed log. Usually a file without the hardened runtime or a missing timestamp, often from a file added to the bundle after signing. |
| `The timestamp service is not available` | Apple's timestamp server is busy. Run again. |
| Users still see a warning | They opened an old download. Check yours with `spctl -a -vvv -t exec "Burrow.app"`: it must say `source=Notarized Developer ID`. |
