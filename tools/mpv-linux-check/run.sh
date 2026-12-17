#!/usr/bin/env bash
# Live MPV-on-Linux verification under Xvfb (spec 0008 follow-up,
# validation 0132). Drives the real app the way the macOS and
# Windows live checks do: a seeded config (MPV backend, one local
# playlist), a generated faststart test stream served over plain
# HTTP, and a Return keypress to play.
#
#   Phase A: no libmpv on the box. The play attempt must fail
#     explicitly: no stream fetch, no confirmed start, app alive.
#   Phase B: libmpv installed (the distro package). The play
#     must reach a confirmed start with a real video output and
#     the stream's dimensions, present moving frames in the
#     player window, and stop cleanly.
#
# Expects: the app already built at target/release/iptv-app,
# plus xvfb, openbox, xdotool, imagemagick, ffmpeg and python3
# on PATH. Runs as root (phase B installs the libmpv package).
set -u
cd "$(dirname "$0")/../.."
APP="$PWD/target/release/iptv-app"
[ -x "$APP" ] || { echo "[mpv-linux-check] $APP missing"; exit 1; }

WORK=$(mktemp -d /tmp/mpvcheck.XXXXXX)
export HOME="$WORK/home"
export TMPDIR="$WORK/tmp"
export DISPLAY=:99
export NO_AT_BRIDGE=1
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
  timeout 20 xdotool windowactivate --sync "$MAIN" key Return
  return 0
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
    if grep -q "GET /test.mp4" "$WORK/server.log"; then
      fail "phase A: the stream was fetched without libmpv"
    else
      pass "phase A: no stream fetch without libmpv"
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
timeout 240 apt-get update -qq; timeout 240 env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends libmpv2 >"$WORK/apt.log" 2>&1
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
    PLAYER=$(xdotool search --name "Player" 2>/dev/null | head -1)
    [ -n "$PLAYER" ] && break
    sleep 1
  done
  if [ -n "$PLAYER" ]; then
    pass "phase B: player window present"
    xwininfo -root -tree >"$WORK/x-tree.txt" 2>&1
    timeout 30 import -window "$PLAYER" "$WORK/shot1.png" 2>/dev/null
    sleep 3
    timeout 30 import -window "$PLAYER" "$WORK/shot2.png" 2>/dev/null
    if [ -s "$WORK/shot1.png" ] && [ -s "$WORK/shot2.png" ]; then
      # Video area: the window minus the controls at the bottom.
      convert "$WORK/shot1.png" -crop 90%x55%+5%+5% +repage "$WORK/v1.png"
      convert "$WORK/shot2.png" -crop 90%x55%+5%+5% +repage "$WORK/v2.png"
      MEAN=$(identify -format "%[mean]" "$WORK/v1.png")
      CHANGED=$(compare -metric AE -fuzz 10% "$WORK/v1.png" "$WORK/v2.png" null: 2>&1)
      say "phase B: video-area mean=$MEAN changed-pixels=$CHANGED"
      awk "BEGIN{exit !($MEAN > 2000)}" && pass "phase B: video area is not black" \
        || fail "phase B: video area is black (mean $MEAN)"
      [ "${CHANGED:-0}" -gt 5000 ] 2>/dev/null && pass "phase B: frames move between screenshots" \
        || fail "phase B: frames do not move (changed pixels ${CHANGED:-0})"
    else
      fail "phase B: could not capture the player window"
    fi
    xdotool windowclose "$PLAYER"
    sleep 3
    if xdotool search --name "Player" >/dev/null 2>&1; then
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
