#!/usr/bin/env bash
# The Screens check's set-up on the emulator, before the app's first start: the made-up person has already answered
# "Allow screenshots in this app?" with Allow, so the pictures show the app (until it's answered, the app hides itself
# from screenshots and the pictures are black). Written only into the debug build's own folder on the test emulator
# (run-as); a release build, and any real install, still starts hidden. Kept the way Calendar keeps it (its state file, with the shared settings under Prefs and True black, a new install's look), not as 0.20.4's Prefs.xml, which would count as taken over and skip first open.
#   screens_seed.sh <package>
set -euo pipefail
pkg="${1:?the package of the app}"
file=files/rust/calendar-app.json
kept='{"Prefs":{"plenty_theme_mode":3,"plenty_screenshots_asked":true,"plenty_secure_screen":false}}'
# handed over as base64 inside the command (adb exec-in's stdin didn't reach run-as on the emulator)
b64="$(printf '%s' "$kept" | base64 -w0)"
adb shell "echo $b64 | run-as $pkg sh -c 'mkdir -p ${file%/*} && base64 -d > $file'"
back="$(adb exec-out run-as "$pkg" cat "$file")"
if [ "$back" != "$kept" ]; then
  echo "screenshots not allowed: $file reads '$back'"
  exit 1
fi
echo "screenshots allowed ($file)"
