#!/bin/sh
# Builds target/release/Tomacko.app, and Tomacko.zip to share it.
set -eu
cd "$(dirname "$0")/../../.."

app=target/release/Tomacko.app
version=$(cargo pkgid -p tomacko-desktop)
version=${version##*[@#]}

cargo build --release --locked -p tomacko-desktop

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/tomacko-desktop "$app/Contents/MacOS/"
cp apps/desktop/assets/icon.icns "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key>
	<string>Tomacko</string>
	<key>CFBundleIdentifier</key>
	<string>io.github.brian-rey-development.tomacko</string>
	<key>CFBundleExecutable</key>
	<string>tomacko-desktop</string>
	<key>CFBundleIconFile</key>
	<string>icon</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>$version</string>
	<key>CFBundleVersion</key>
	<string>$version</string>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSLocalNetworkUsageDescription</key>
	<string>Tomacko sends your books to your e-reader over Wi-Fi.</string>
</dict>
</plist>
PLIST
# An ad hoc signature, valid on this Mac. Distribution needs a Developer ID.
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" target/release/Tomacko.zip
echo "$app"
