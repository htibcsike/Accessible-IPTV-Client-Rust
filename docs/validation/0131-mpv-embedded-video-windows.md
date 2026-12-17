# 0131 — Optional embedded MPV: embedded video on Windows (spec 0008 section 7.1)

Follow-up to 0130, released as v0.4.66. The foundation slice
was audio-first (video output `null`) and had no live Windows
evidence: no Windows libmpv existed in the test environment.
Brandon's instruction for this slice: "test with Windows
libmpv and ensure video works." This note records the video
implementation and the live Windows test evidence.

## What shipped

- `iptv-mpv`: `MpvEngine::new(window: Option<usize>)`. With a
  realized native handle the client initializes with `wid`
  set to that handle and no `vo` option, so libmpv's default
  video output renders into the given surface. With no handle
  (or a zero handle) it keeps the foundation behaviour:
  `vo=null`, audio-only. The engine records the surface it
  was created with (`embedded_window()`), and gains
  `video_dimensions()` (the decoded `video-params` size) and
  `current_vo()` accessors for diagnostics. Off Windows the
  engine still reports itself unavailable before any library
  is touched, exactly as in 0.4.65.
- `iptv-app`: `wid` is fixed at client initialization, so the
  surface is captured on the UI thread per load, by the same
  rule the VLC path uses: the player window's media-control
  handle while video is visible for that play, no window
  otherwise. The handle travels on the MPV load op to the ops
  worker; the worker reuses the live engine only when its
  recorded surface matches the wanted one and otherwise
  creates a matching engine, which the load reply then
  adopts. On a confirmed start the player poll logs one
  sanitized line (spec 0008 section 7.3): the output driver
  and the decoded size, never the stream address.
- VLC remains the default and its paths are unchanged; MPV
  stays opt-in via `internal_player_backend`; a missing or
  incompatible libmpv still fails explicitly with the
  "Choose VLC under Options, Built-in Playback Engine"
  guidance and no silent fallback; live history still
  records only on a confirmed start.

## Live Windows test (2026-12-17, DeskNasBox)

Environment: the v0.4.66 Windows package from the release
workflow's dry-run build, unpacked on Brandon's Windows
machine (DeskNasBox). libmpv was runtime-provided, never
bundled: `libmpv-2.dll` from shinchiro's mpv-dev build for
Windows (SourceForge project mpv-player-windows, folder
/libmpv/, archive `mpv-dev-x86_64-20261108-git-55d3feb45c.7z`),
reporting **mpv v0.42.0-5-g55d3feb45**, placed beside
`iptv-app.exe`, the first position in the adapter's search
order. The app was seeded with a config selecting the MPV
backend (`internal_player_backend: "mpv"`,
`show_player_on_enter: true`) and one local playlist whose
single channel points at a generated test stream: H.264
1280x720 + AAC in MP4 (ffmpeg testsrc2 + sine, 180 s),
served over direct HTTP from a plain file server on the
test LAN. Brandon's own config file was backed up before
seeding and restored afterwards. The app ran in the
interactive desktop session and was driven programmatically
(UI Automation for window/element discovery, Win32 messages
for the transport controls, window-child enumeration and
screenshots of the video surface with pixel analysis).

Evidence, item by item:

- Backend selection: with the seeded config the app loaded
  libmpv from the app directory and the MPV path took the
  play; nothing fell back to VLC.
- Confirmed start with a real video track: the app log
  records `MPV playback confirmed: vo gpu-next, video
  1280x720` — playback reached the engine's confirmed-start
  state (PLAYBACK_RESTART) with the **gpu-next** video
  output (not the null driver) and the stream's real
  decoded dimensions, 1280x720. The player window title
  read "Playing MPV Video Test. - Player".
- The video renders inside the app window: enumerating the
  player window's children shows a window of class **mpv**,
  titled "test.mp4 - mpv", sized 1016x447, exactly filling
  the app's media-control surface — libmpv's own embedded
  rendering window created through `wid`. Screenshots of
  that surface: 923–952 distinct sampled colours, 77.6% of
  sampled pixels non-black, and 11–13% of sampled pixels
  changing between frames 3 s apart (the moving test
  pattern). The surface is not black and not frozen.
- Pause and resume route to MPV: clicking the player's
  Pause button froze the embedded frame (0.0% pixel change
  over 3 s, against 13.1% while playing); clicking it again
  resumed motion (7.2% change).
- Volume routes through the player: the volume slider
  (range 0–200, identified by range against the 0–1000 seek
  slider) was driven 100 → 40 → 100 with the value read
  back at each step.
- Stop routes to MPV: clicking Stop closed the player
  window and the mpv child window was destroyed.
- Unavailable path unchanged: with `libmpv-2.dll` renamed
  away, the same play produced the explicit status text
  "MPV is not available: the libmpv library could not be
  loaded (libmpv.dll: LoadLibraryExW failed) Choose VLC
  under Options, Built-in Playback Engine, to use the
  standard player." — no silent VLC fallback. The DLL was
  restored after the check.
- Repeatability: the full play sequence was run four times
  end to end. Three runs confirmed playback in about 2 s.
  One run's first connection to the ad-hoc file server
  stalled for about 80 s before the stream was fetched;
  playback then confirmed, rebuffered briefly, and played.
  The stall did not recur and is attributed to the test
  rig's network path, not the app: the server log shows
  the stream was not requested until the stall cleared.

## Gates and release notes

- Mac gate for the change: `cargo fmt --all -- --check`
  clean, `cargo clippy --workspace --all-targets --
  -D warnings` clean, `cargo test --workspace` 698 passed,
  0 failed, 5 ignored (697/0/5 at v0.4.65; +1 for the new
  `init_options` surface test).
- The v0.4.66 dry-run build passed the Windows and macOS
  legs at first attempt. Its Linux leg failed one unrelated
  test, `saved_searches::tests::scan_carries_variant_entries_for_scoped_rules`
  (SQLite "duplicate column name: norm_name" in a test
  fixture), which passed in the v0.4.65 release run hours
  earlier and is untouched by this change; the failed-jobs
  rerun passed the full Linux leg, so the failure is a
  one-off fixture flake, not a regression.
- The Windows artifact used for this test is the same
  package the release workflow publishes; libmpv is not
  part of it.

## Not covered here

- Screen-reader behaviour (NVDA/JAWS) with the MPV player
  window: not drivable in this environment. htibcsike has
  offered Windows keyboard and JAWS/NVDA testing; the
  player's controls, menus and announcements are the same
  wx surfaces the VLC path uses.
- MPV video on macOS/Linux: the backend still reports
  itself unavailable off Windows in this slice, by design.
- MPV audio-track selection, interactive seek and the
  other items deferred in 0130 remain deferred.
- A real provider stream (the test used a local file
  served over HTTP): the load path is the same direct-HTTP
  path the foundation designed for, but no provider stream
  was played in this test.
