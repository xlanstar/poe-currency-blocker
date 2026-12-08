#!/usr/bin/env bash
# Captures docs/brand/app.png from the desktop app (see docs/brand.md).
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build -p pcb-app

home=$(mktemp -d)
config="$home/Library/Application Support/poe-currency-blocker"
mkdir -p "$config"
printf en >"$config/language.txt"
printf '"maximum life|attack speed"' >"$config/favorites.txt"
printf '%s\n' '"maximum life|attack speed"' '"+# to level of all" "!of the"' \
  '"Merciless|Tyrannical" "!of the Lynx"' '"increased rarity" "!of the"' >"$config/recent.txt"

HOME=$home target/debug/pcb-app &
app=$!
trap 'kill $app' EXIT
sleep 3

swift=$(mktemp -d)
cat >"$swift/window.swift" <<'EOF'
import CoreGraphics
let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as! [[String: Any]]
let window = windows.first {
  ($0[kCGWindowOwnerPID as String] as? Int32) == Int32(CommandLine.arguments[1])
    && ($0[kCGWindowLayer as String] as? Int) == 0
}!
let bounds = CGRect(dictionaryRepresentation: window[kCGWindowBounds as String] as! CFDictionary)!
print(window[kCGWindowNumber as String]!, Int(bounds.minX), Int(bounds.minY))
EOF
cat >"$swift/click.swift" <<'EOF'
import CoreGraphics
import Foundation
let point = CGPoint(x: Double(CommandLine.arguments[1])!, y: Double(CommandLine.arguments[2])!)
for type in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
  CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)!.post(tap: .cghidEventTap)
  usleep(80_000)
}
EOF

read -r id x y < <(swift "$swift/window.swift" "$app")
click() { swift "$swift/click.swift" $((x + $1)) $((y + $2)); sleep 1; }
click 150 205 # first recent pattern
click 421 97  # guard switch
screencapture -x -o -l "$id" docs/brand/app.png
