#!/usr/bin/env bash
# Live MPV-on-Linux verification under Xvfb (spec 0008 follow-up,
# validation 0132). Drives the real app the way the macOS and
# Windows live checks do: a seeded config (MPV backend, one local
# playlist), a generated faststart test stream served over plain
# HTTP, and a Return keypress to play.
#
#   Phase A: no libmpv on the box. The play attempt must fail
#     explicitly: no confirmed start, no Playing window, app
#     alive. (Whether the stream URL is fetched proves nothing:
#     the app's media-type probe fetches it at playlist load,
#     whatever engine is configured.)
#   Phase B: libmpv installed (the distro package). The play
#     must reach a confirmed start with a real video output and
#     the stream's dimensions, present moving frames in the
#     player window, and stop cleanly.
#
# Expects: the app already built at target/release/iptv-app,
# plus xvfb, openbox, xdotool, x11-utils, imagemagick, ffmpeg
# and python3 on PATH. Runs as root (phase B installs the
# libmpv package).
set -u
cd "$(dirname "$0")/../.."
APP="$PWD/target/release/iptv-app"
[ -x "$APP" ] || { echo "[mpv-linux-check] $APP missing"; exit 1; }

WORK=$(mktemp -d /tmp/mpvcheck.XXXXXX)
export HOME="$WORK/home"
export TMPDIR="$WORK/tmp"
export DISPLAY=:99
export NO_AT_BRIDGE=1
# Window titles must survive as text: under a POSIX locale GTK
# mangles the player title's em dash and name searches miss it.
export LANG=C.UTF-8
mkdir -p "$HOME/.config/AccessibleIPTVClient" "$TMPDIR" "$WORK/site"
FAILURES=0
say() { echo "[mpv-linux-check] $*"; }
pass() { say "PASS: $*"; }
fail() { say "FAIL: $*"; FAILURES=$((FAILURES + 1)); }

# The test stream: moov-first MP4 (a plain-HTTP server cannot
# seek, so a moov-at-end file could never start).
ffmpeg -y -v error -f lavfi -i testsrc2=size=1280x720:rate=30 \
  -f lavfi -i sine=frequency=440:sample_rate=48000 \
  -c:v libx264 -pix_fmt yuv420p -c:a aac -movflags +faststart \
  -t 120 "$WORK/site/test.mp4" || { say "ffmpeg failed"; exit 1; }
printf '#EXTM3U\n#EXTINF:-1,MPV Video Test\nhttp://127.0.0.1:8899/test.mp4\n' \
  > "$WORK/site/test.m3u"
cat > "$HOME/.config/AccessibleIPTVClient/iptvclient.conf" <<EOF2
{"internal_player_backend": "mpv", "show_player_on_enter": true, "auto_check_updates": false, "epg_enabled": false, "playlists": ["$WORK/site/test.m3u"]}
EOF2
(cd "$WORK/site" && python3 -m http.server 8899 --bind 127.0.0.1 >"$WORK/server.log" 2>&1 &)
Xvfb :99 -screen 0 1280x800x24 >"$WORK/xvfb.log" 2>&1 &
sleep 2
openbox >"$WORK/openbox.log" 2>&1 &
sleep 1

LOG="$TMPDIR/logs/iptvclient_epg_debug.log"
APP_PID=""
stop_app() {
  if [ -n "$APP_PID" ] && kill -0 "$APP_PID" 2>/dev/null; then
    kill "$APP_PID" 2>/dev/null
    for _ in $(seq 1 10); do
      kill -0 "$APP_PID" 2>/dev/null || break
      sleep 1
    done
    kill -9 "$APP_PID" 2>/dev/null
  fi
  APP_PID=""
}

launch_and_play() {
  rm -f "$LOG"
  "$APP" >"$WORK/app-$1.log" 2>&1 &
  APP_PID=$!
  MAIN=""
  for _ in $(seq 1 30); do
    MAIN=$(xdotool search --name "Accessible IPTV Client" 2>/dev/null | head -1)
    [ -n "$MAIN" ] && break
    sleep 1
  done
  if [ -z "$MAIN" ]; then
    fail "phase $1: main window never appeared"
    return 1
  fi
  sleep 2
  timeout 20 xdotool windowactivate --sync "$MAIN"
  # The first Return can land before the playlist has loaded;
  # retry until the player opens or the start is confirmed.
  for _ in 1 2 3; do
    timeout 10 xdotool key Return
    sleep 4
    dismiss_dialogs
    if xdotool search --name "Player" >/dev/null 2>&1; then break; fi
    if grep -q "MPV playback confirmed" "$LOG" 2>/dev/null; then break; fi
  done
  return 0
}

# The basic player's MediaCtrl (GStreamer) raises a "video sink"
# error dialog at player-window creation on plugin-minimal
# systems. It belongs to the basic player, not to this check;
# dismiss it so it cannot sit over the windows under test.
dismiss_dialogs() {
  local dlg
  dlg=$(timeout 10 xdotool search --name "Iptv-app Error" 2>/dev/null | head -1)
  if [ -n "$dlg" ]; then
    say "NOTE: dismissed the basic player's video-sink dialog (minimal-container artifact)"
    timeout 10 xdotool windowactivate --sync "$dlg" key Return
    sleep 1
  fi
}

# ---------------- Phase A: no libmpv ----------------
say "STAGE: phase A"
if ldconfig -p | grep -q libmpv; then
  say "NOTE: libmpv already present in phase A; the unavailable path is not exercised"
else
  : >"$WORK/server.log"
  if launch_and_play A; then
    sleep 8
    if kill -0 "$APP_PID" 2>/dev/null; then
      pass "phase A: app alive after the failed play"
    else
      fail "phase A: app died on the unavailable path"
    fi
    if timeout 10 xdotool search --name "Playing" >/dev/null 2>&1; then
      fail "phase A: a Playing window appeared without libmpv"
    else
      pass "phase A: no Playing window without libmpv"
    fi
    if grep -q "MPV playback confirmed" "$LOG" 2>/dev/null; then
      fail "phase A: playback confirmed without libmpv"
    else
      pass "phase A: no confirmed start without libmpv"
    fi
  fi
  stop_app
fi

# ---------------- Phase B: distro libmpv ----------------
say "STAGE: phase B"
# libmpv2 is the package under test. The Mesa packages give the
# X server a software GL stack (the GPU video outputs refuse to
# start without one in a VM); the GStreamer base set is what a
# desktop install carries for the app's basic player.
timeout 240 apt-get update -qq; timeout 240 env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends libmpv2 libgl1-mesa-dri libegl-mesa0 libglx-mesa0 gstreamer1.0-plugins-base >"$WORK/apt.log" 2>&1
if ldconfig -p | grep -q libmpv; then
  pass "phase B: libmpv installed ($(ldconfig -p | grep -o 'libmpv\.so[^ ]*' | head -1))"
else
  fail "phase B: libmpv package installed but no libmpv in the loader cache"
fi
: >"$WORK/server.log"
if launch_and_play B; then
  CONFIRMED=""
  for _ in $(seq 1 30); do
    if grep -Eq "MPV playback confirmed: vo (gpu-next|gpu), video 1280x720" "$LOG" 2>/dev/null; then
      CONFIRMED=1
      break
    fi
    sleep 1
  done
  if [ -n "$CONFIRMED" ]; then
    pass "phase B: confirmed start ($(grep -o 'MPV playback confirmed.*' "$LOG" | head -1))"
  else
    fail "phase B: no confirmed start with a video output in 30 s"
  fi
  if grep -q "GET /test.mp4" "$WORK/server.log"; then
    pass "phase B: stream fetched over HTTP"
  else
    fail "phase B: stream never fetched"
  fi
  PLAYER=""
  for _ in $(seq 1 15); do
    PLAYER=$(timeout 10 xdotool search --name "Player" 2>/dev/null | head -1)
    [ -n "$PLAYER" ] && break
    sleep 1
  done
  if [ -n "$PLAYER" ]; then
    pass "phase B: player window present"
    timeout 15 xwininfo -root -tree >"$WORK/x-tree.txt" 2>&1
    if grep -q '"mpv"' "$WORK/x-tree.txt"; then
      pass "phase B: an mpv rendering window sits in the player window"
    else
      fail "phase B: no mpv rendering window in the window tree"
    fi
    say "STAGE: phase B screenshots"
    # Capture the root window and crop the mpv rendering
    # window's own rectangle out of it (its absolute geometry
    # is in the tree dump). Capturing the player window alone
    # is not reliable evidence: under some X/GL paths a parent
    # window capture does not include a GL child window's
    # content, while the composited screen is what a user
    # actually sees.
    MPV_RECT=$(grep '"mpv"' "$WORK/x-tree.txt" 2>/dev/null | head -1 | awk '{for(i=1;i<=NF;i++){if($i ~ /^[0-9]+x[0-9]+\+/){split($i,a,"x"); split(a[2],b,"+"); w=a[1]; h=b[1]} if($i ~ /^\+[0-9]+\+[0-9]+$/){split($i,c,"+"); x=c[2]; y=c[3]}}} END{if(w&&h&&x&&y) printf "%dx%d+%d+%d", w, h, x, y}')
    timeout 30 import -window root "$WORK/shot1.png" 2>/dev/null
    sleep 3
    timeout 30 import -window root "$WORK/shot2.png" 2>/dev/null
    if [ -n "$MPV_RECT" ] && [ -s "$WORK/shot1.png" ] && [ -s "$WORK/shot2.png" ]; then
      timeout 30 convert "$WORK/shot1.png" -crop "$MPV_RECT" +repage "$WORK/v1.png"
      timeout 30 convert "$WORK/shot2.png" -crop "$MPV_RECT" +repage "$WORK/v2.png"
      MEAN=$(timeout 15 identify -format "%[mean]" "$WORK/v1.png")
      CHANGED=$(timeout 30 compare -metric AE -fuzz 10% "$WORK/v1.png" "$WORK/v2.png" null: 2>&1)
      say "phase B: video-strip mean=$MEAN changed-pixels=$CHANGED"
      awk "BEGIN{exit !($MEAN > 5000)}" && pass "phase B: video strip is not black" \
        || fail "phase B: video strip is black (mean $MEAN)"
      [ "${CHANGED:-0}" -gt 1000 ] 2>/dev/null && pass "phase B: frames move between screenshots" \
        || fail "phase B: frames do not move (changed pixels ${CHANGED:-0})"
    else
      fail "phase B: could not capture the video area"
    fi
    say "STAGE: phase B stop"
    timeout 10 xdotool windowclose "$PLAYER"
    sleep 3
    if timeout 10 xdotool search --name "Player" >/dev/null 2>&1; then
      fail "phase B: player window still open after close (stop)"
    else
      pass "phase B: stop via player close"
    fi
  else
    fail "phase B: player window never appeared"
  fi
fi
stop_app

# The stream file is regenerable bulk; keep the artifact small.
rm -f "$WORK/site/test.mp4"
say "artifacts in $WORK"
if [ "$FAILURES" -eq 0 ]; then
  say "RESULT: all checks passed"
  exit 0
fi
say "RESULT: $FAILURES check(s) failed"
exit 1
