#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 4 ]; then
  echo "usage: $0 <app-bundle> <executable> <version> <minimum-macos-version>" >&2
  exit 2
fi

app="$1"
binary="$2"
version="$3"
minimumSystemVersion="$4"
# Fork: own name and bundle id.
bundleId="${MACOS_BUNDLE_ID:-com.hra42.burrow}"

mkdir -p "$app/Contents/Resources"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Burrow</string>
    <key>CFBundleDisplayName</key>
    <string>Burrow</string>
    <key>CFBundleIdentifier</key>
    <string>$bundleId</string>
    <key>CFBundleExecutable</key>
    <string>$binary</string>
    <key>CFBundleIconFile</key>
    <string>icon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>LSMinimumSystemVersion</key>
    <string>$minimumSystemVersion</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key>
            <string>app.rusty-teams.teams.msteams</string>
            <key>CFBundleURLSchemes</key>
            <array>
                <string>msteams</string>
                <string>web+msteams</string>
            </array>
        </dict>
    </array>
    <key>NSMicrophoneUsageDescription</key>
    <string>Burrow uses your microphone for calls.</string>
    <key>NSCameraUsageDescription</key>
    <string>Burrow uses your camera for video calls.</string>
    <key>NSScreenCaptureUsageDescription</key>
    <string>Burrow shares your screen in meetings.</string>
    <key>NSAudioCaptureUsageDescription</key>
    <string>Burrow shares your computer sound in meetings when you turn that on.</string>
    <key>NSBluetoothAlwaysUsageDescription</key>
    <string>Burrow's sign-in browser uses Bluetooth to reach your phone when you sign in with a passkey.</string>
</dict>
</plist>
PLIST
