#!/bin/bash
set -eu
cd "$(dirname "$0")"
app="Washol.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp Washol/Fajar-v2/Washol.icns Washol/Fajar-v2/Washol-Hijau.png "$app/Contents/Resources/"
swiftc -vfsoverlay "$PWD/overlay.yaml" -target arm64-apple-macos14.0 -module-cache-path /private/tmp/iman-vfs Schedule.swift Indicators.swift App.swift -o "$app/Contents/MacOS/WaktuSalat"
cp Info.plist "$app/Contents/"
codesign --force --sign - "$app"
codesign --verify "$app"
