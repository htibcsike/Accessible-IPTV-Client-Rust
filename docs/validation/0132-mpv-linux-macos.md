# 0132 — Optional embedded MPV: the backend on Linux and macOS (spec 0008 follow-up)

Follow-up to 0130 and 0131, released as v0.4.67. Through
v0.4.66 the MPV backend reported itself unavailable off
Windows by design: the menu item was disabled and
`MpvEngine::new` returned Unavailable before any library was
touched. Brandon's instruction for this slice: "Make sure
mpv works on Linux, and Mac." This note records the
enablement, the per-platform video mechanisms, and the live
evidence on both platforms.

## What shipped

- `iptv-mpv`: the platform gate is gone.
  `platform_supported()` is now Windows, Linux and macOS.
  The behaviour contract is the one Windows shipped with:
  the `internal_player_backend` setting selects the backend,
  switching applies on the next play, a missing or
  incompatible libmpv (client API major other than 2, or
  mandatory symbols missing) fails the play explicitly with
  the "Choose VLC" message, there is no silent fallback,
  and live history is written only on a confirmed start.
  VLC stays the default and its paths are untouched. libmpv
  stays runtime-provided and is never bundled.
- Loader search order now covers the normal per-platform
  locations: on macOS the Homebrew prefixes
  (`/opt/homebrew/lib`, `/usr/local/lib`) for
  `libmpv.2.dylib`; on Linux the bare names plus
  `/usr/lib/x86_64-linux-gnu`, `/usr/lib/aarch64-linux-gnu`,
  `/usr/lib64` and `/usr/lib` for `libmpv.so.2`/`.so.1`
  (the distro packages: Debian/Ubuntu `libmpv2`, Fedora
  `libmpv2`/`mpv-libs`).
- Video surfaces (`MpvSurface`): Windows keeps `wid`
  embedding (unchanged from 0131). Linux on X11 embeds with
  `wid` into the player window's media-control window,
  resolved on the UI thread (see "Linux live check" for why
  it is the media control and not the panel). Linux on
  Wayland and macOS use the libmpv render API in its
  software form (`vo=libmpv`,
  `MPV_RENDER_API_TYPE_SW`) into the app's video panel:
  frames are rendered into a pixel buffer the panel paints.
  The session-type choice on Linux is made per load:
  `GDK_BACKEND` first, then `XDG_SESSION_TYPE`, then
  `WAYLAND_DISPLAY`.
- Why software rendering for the render-API platforms:
  Homebrew's macOS libmpv 0.42.0 is built without OpenGL
  (it rejects `gpu-api=opengl`, and creating an OpenGL
  render context against it crashes), so the established
  Cocoa GL embedding pattern cannot work with the libmpv
  macOS users actually have. The software render context
  works there, and the same code path serves Wayland,
  where `wid` does not apply. On X11 the GPU outputs are
  used, with `gpu-sw=yes` set on Linux so software-rendered
  GL setups (VMs, llvmpipe) embed instead of falling down
  the VO chain to outputs that do not embed at all.
- `iptv-app`: the MPV menu item is no longer disabled off
  Windows. The render surface is a dedicated panel in the
  player window (accessibility label "Video"); a 33 ms
  timer pumps frames while MPV plays, the paint handler
  draws the latest frame, and resize forces a re-render.
  Surface visibility follows the active engine exactly as
  the VLC/media surfaces did.

## macOS live check (Brandon's Mac, Homebrew libmpv)

Environment: macOS on Apple Silicon, Homebrew mpv 0.42.0_1
(libmpv client API 2.0.0) at `/opt/homebrew/lib`. The app
was driven programmatically (System Events/AX) against a
scratch HOME; Brandon's real configuration was never
touched. The test stream is the same generated faststart
1280x720 testsrc2+sine MP4 served over plain HTTP as the
Windows check used (moov-first: a plain-HTTP server cannot
seek, and a moov-at-end file fails in every player).

- Backend selectable and confirmed start: the log records
  "MPV playback confirmed: vo libmpv, video 1280x720"
  twice (two separate plays), and the server logged the
  stream fetch.
- Rendering: a screenshot of the player window shows the
  test pattern in the video surface; the video region
  measured 99.05% non-black with 218 sampled colours, and
  8.46% of sampled pixels changed over 3 s of playback.
- Pause froze the frame (0.000% pixel change over 3 s);
  resume restored motion (3.29% over 2 s). The volume
  slider was set to 40 through the accessibility tree and
  read back as 40.0. Stop closed the player window and
  ended the session.
- Unavailable path: with both Homebrew libmpv symlinks
  renamed away, the same play produced the status text
  "MPV is not available: the libmpv library could not be
  loaded (/usr/local/lib/libmpv.dylib: dlopen failed)
  Choose VLC under Options, Built-in Playback Engine, to
  use the standard player." and no stream was fetched for
  playback. The symlinks were restored and the happy path
  re-verified.

## Linux live check (GitHub Actions, Xvfb)

A reusable harness lives in the repo at
`tools/mpv-linux-check/run.sh` with a manual-dispatch
workflow (`.github/workflows/mpv-linux.yml`): a Debian 13
container, Xvfb + openbox, the same seeded config and test
stream. Phase A runs with no libmpv installed (the play
must fail explicitly: no confirmed start, no Playing
window, app alive). Phase B installs the distro package
(`libmpv2`, libmpv.so.2) plus a Mesa software GL stack and
repeats the play. Run 50188904324 on 0d98e1f passed every
check:

- Phase A: app alive after the failed play; no Playing
  window; no confirmed start.
- Phase B: libmpv.so.2 present; "MPV playback confirmed:
  vo gpu, video 1280x720"; stream fetched over HTTP;
  player window present; an mpv rendering window sits in
  the player window; the video area measured mean
  brightness 22702 with 4351 pixels changing between
  screenshots 3 s apart; stop via player close.
- The screenshot oracle captures the composited root
  window and crops the mpv window's own rectangle out of
  it: under the CI X/GL path a capture of the parent
  window alone does not include the GL child's content.
  Two earlier runs failed on harness defects of exactly
  this kind (a missing xwininfo package, the parent-window
  capture), and one stalled in an unbounded post-play X
  call; the harness now bounds every external call.

The same build was also driven by hand in a local Debian
13 container (ARM64) during development, where the
following was established before the CI run:

- Confirmed start: "MPV playback confirmed: vo gpu, video
  1280x720".
- The window tree shows libmpv's own rendering window
  (class "mpv") exactly filling the media-control window
  (548x132 at the check size), and tracking a player-window
  resize to 630x217 exactly.
- Screenshots during playback show the test pattern
  letterboxed in the video strip, animating between
  frames, at both sizes.
- The check found and fixed five defects the unit suite
  could not: the GTK type-check symbol is spelled
  `g_type_check_instance_is_a` in current GLib (the old
  name resolves to nothing, which had silently failed
  every X11 resolution); GTK can deliver size/paint events
  inside another handler, which panicked on a RefCell
  reborrow (now a try-borrow that skips the tick); a plain
  wx panel has no X window of its own under wxGTK (the
  media control is the widget with one); the GPU outputs
  refuse software-rendered contexts without `gpu-sw=yes`;
  and on a fast first play the widget hierarchy may not be
  realized yet when the surface is resolved, so
  `gtk_widget_get_window` silently returned an ancestor
  window and mpv rendered where the toolkit paints over
  it (the hierarchy is now realized from the toplevel
  first, and the resolved window must match the widget's
  allocation size).
- One artifact of the minimal container, not of the app:
  the basic player's GStreamer MediaCtrl raises a "Could
  not find a suitable video sink" dialog at player-window
  creation when the box has almost no GStreamer plugins.
  It appears with any backend selected, does not block
  playback, and the harness dismisses it when present. A
  normal desktop install carries the plugins it looks for.

## Gates and release notes

- Mac gate for the change: `cargo fmt --all -- --check`
  clean, `cargo clippy --locked --workspace --all-targets
  -- -D warnings` clean, `cargo test --locked --workspace`
  700 passed, 0 failed, 5 ignored (698/0/5 at v0.4.66; +2
  net for the platform-support and loader-path tests).
- Released as v0.4.67 (tag at 730c2c5), release run
  50194938091: all three platform builds, both Linux
  smoke jobs (Debian 13, Fedora 45) and the publish job
  succeeded; the release workflow's own gates (fmt,
  clippy, workspace tests) passed on all three platforms
  in that run. The 7-asset set was verified identical on
  GitHub and Forgejo: accessible-iptv-client.dmg
  (66,520,576 bytes), .dmg.minisig, .tar.gz
  (104,318,682), .tar.gz.minisig, .zip (108,495,458),
  .zip.minisig, update-manifest.json.
- The first release attempt (run 50190679130, tag at
  bbaecf4) failed its Linux leg before anything was
  published: the workflow's rustup install hit a $HOME/euid
  environment error, and behind it the Linux-only clippy
  run caught three lints in the new X11 code (doc
  backticks, a missing #[must_use], a cast) that the Mac
  gate cannot see because the code does not compile there.
  The lints were fixed in 730c2c5, the unpublished tag was
  moved to that commit, and the release was re-dispatched.
  The Linux clippy/test gate now also runs in the local
  container before a release dispatch.

## Not covered here

- A real Linux desktop: the Linux evidence is Xvfb in CI
  and a local container, not physical hardware with a
  compositor. The X11 mechanism is the standard `wid`
  embedding and the loader covers the normal distro
  packages, but no physical Linux box was available.
- Wayland live: no Wayland compositor was available in
  either environment. The Wayland path is the same
  software render-API code that is live-verified on
  macOS, selected by session detection that is unit
  tested; it has not run under a real compositor.
- Screen-reader behaviour (NVDA/JAWS/VoiceOver/Orca) with
  the MPV player window: not drivable in these
  environments. The player's controls, menus and
  announcements are the same wx surfaces the VLC path
  uses.
- MPV audio-track selection and interactive seek remain
  unavailable in-app on all platforms, as recorded in
  0130/0131; they are not part of this slice.
- A real provider stream (the tests used a local file
  served over HTTP): the load path is the direct-HTTP
  path the foundation designed for, but no provider
  stream was played.
