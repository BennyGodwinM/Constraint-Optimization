#!/usr/bin/env bash
# Capture user-guide screenshots from the real desktop app (acd-ui) and the HTML reports.
#
# Runs the release build under a virtual X server, drives it with xdotool, and writes PNGs to
# docs/_static/screenshots/. Linux only (the screenshots look the same as on Windows because
# egui draws its own widgets).
#
#   sudo apt-get install xvfb xdotool imagemagick libxkbcommon-x11-0 libgl1-mesa-dri
#   cargo build --release -p acd -p acd-ui -p acd-mdo
#   bash docs/tools/capture_screenshots.sh
#
# Re-run it whenever the UI changes; the guide pages reference the files by name.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BIN="$ROOT/target/release"
OUT="$ROOT/docs/_static/screenshots"
TMP="$(mktemp -d)"
mkdir -p "$OUT"
export DISPLAY="${ACD_SHOT_DISPLAY:-:97}"
export LIBGL_ALWAYS_SOFTWARE=1
W=1280; H=780

Xvfb "$DISPLAY" -screen 0 "${W}x${H}x24" >/dev/null 2>&1 &
XVFB=$!
trap 'kill $XVFB 2>/dev/null || true; rm -rf "$TMP"' EXIT
sleep 1

shot() { # shot <name>: park the mouse off the plot, let egui settle, grab the screen
  xdotool mousemove 5 775
  sleep "${2:-1.5}"
  import -window root "$OUT/$1.png"
  echo "  $1.png"
}

start_ui() { # start_ui [tab]
  "$BIN/acd-ui" ${1:-} >/dev/null 2>&1 &
  UI=$!
  sleep 5
  xdotool windowfocus --sync "$(xdotool search --name 'Aircraft Constraint Designer' | head -1)" || true
}

click() { xdotool mousemove "$1" "$2"; sleep 0.3; xdotool mousedown 1; sleep 0.2; xdotool mouseup 1; sleep 0.5; }
drag_x() { # drag_x <x0> <y> <x1>: drag a slider in small steps so egui sees the motion
  xdotool mousemove "$1" "$2"; sleep 0.3; xdotool mousedown 1
  local step=$(( ($3 - $1) / 8 )) x=$1
  for _ in 1 2 3 4 5 6 7 8; do x=$((x + step)); sleep 0.1; xdotool mousemove "$x" "$2"; done
  sleep 0.2; xdotool mouseup 1; sleep 1
}
stop_ui() { kill $UI 2>/dev/null || true; wait $UI 2>/dev/null || true; }

load_project() { # load_project <path>: type the path into the Load box and press Load
  click 150 53
  xdotool key ctrl+a
  xdotool type --delay 30 "$1"
  sleep 0.5
  click 321 53
  sleep 2
}

echo "Desktop app:"
start_ui;          shot ui-diagram-fighter;  stop_ui
start_ui surface;  shot ui-surface-fighter;  stop_ui
start_ui buildup;  shot ui-buildup-fighter;  stop_ui

# Units switched to SI.
start_ui
click 55 105
click 40 131     # "SI" entry of the drop-down
shot ui-diagram-fighter-si
stop_ui

# Live slider: drag CLmax takeoff to the right and watch the takeoff line move.
start_ui
drag_x 57 243 105
shot ui-diagram-fighter-clmax-to
stop_ui

# Objective drop-down open.
start_ui
click 60 126
sleep 1
import -window root "$OUT/ui-objective-menu.png"; echo "  ui-objective-menu.png"
stop_ui

# Tactical airlifter, loaded through the Load box. (The turboprop trainer is not shown in the
# desktop app: its engine_specific = 450 is outside the slider range, which egui clamps, so the
# UI would silently change the project. Tracked as a UI issue.)
for tab in "" surface buildup; do
  start_ui $tab
  load_project "$ROOT/examples/tactical_airlifter.toml"
  shot "ui-${tab:-diagram}-airlifter"
  stop_ui
done

# 3D surface rotated by dragging.
start_ui surface
xdotool mousemove 800 400; sleep 0.3; xdotool mousedown 1
for p in "830 395" "870 388" "910 380" "950 372" "990 365"; do sleep 0.1; xdotool mousemove $p; done
sleep 0.2; xdotool mouseup 1
shot ui-surface-rotated
stop_ui

echo "Reports (rendered with Playwright/Chromium):"
"$BIN/acd" run "$ROOT/examples/fighter.toml" --out "$TMP/fighter" >/dev/null
"$BIN/acd-mdo" run "$ROOT/examples/turboprop_trainer.toml" --out "$TMP/trainer" >/dev/null
node "$ROOT/docs/tools/shoot_reports.js" "$TMP/fighter/report.html" "$OUT/report-fighter" \
                                        "$TMP/trainer/mdo_report.html" "$OUT/mdo-report-trainer"
