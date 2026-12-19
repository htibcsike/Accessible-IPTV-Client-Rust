# 0137 - Accessible multi-band equalizer (PR #217 follow-up)

Tibor's two PR #217 proposals were accepted as independent
follow-ups, subtitles first (0136, v0.4.71). This release,
v0.4.72, is the equalizer slice: an accessible multi-band
equalizer for both built-in engines.

## What shipped

Playback > Equalizer in the player window opens a dialog with
an Enable equalizer switch, a Preset choice (Flat, Bass
boost, Treble boost, Vocal clarity, Classical, Rock, Pop,
Dance, Soft, Headphones, plus Custom), a Preamp slider and
ten band sliders at libVLC's frequencies (60, 170, 310, 600,
1000, 3000, 6000, 12000, 14000, 16000 Hz). Gains are whole
decibels from -20 to +20; every slider's spoken name carries
its band and value ("60 Hz band, 6 decibels"). Changes
preview live on the playing engine. Choosing a preset
switches the equalizer on; moving a slider turns the preset
into Custom; Reset zeroes every slider. OK persists the
settings under the shared `equalizer` config key
({enabled, preset, preamp_db, bands_db}, the identical shape
the Python edition writes); Cancel and Escape restore the
opening settings on the live engine and save nothing.

One settings value in `iptv-core` drives both engines, so a
curve means the same thing under either: libVLC's native
10-band equalizer (optional symbols, the handle kept while
set and released on replace or drop) and MPV's `af` property
as a lavfi equalizer chain, applied on the ops worker before
each load and live from the dialog. Disabled or flat settings
detach the filter on both engines. Config reading tolerates
missing, partial and malformed values: gains round to whole
decibels and clamp to -20..+20, non-finite values become 0,
and the preset name is re-derived from the curve so it can
never announce a preset the sliders do not show. The MPV
filter string is built only from sanitized whole-decibel
gains.

No silent failure: the basic player, a libVLC without the
equalizer entry points, and an engine refusal are all
announced in the dialog (once per outcome change) and on the
player status line after OK, after an MPV load, and at a VLC
or basic-player play start. Playback itself never fails over
the equalizer. Hungarian strings and guide section included
for Tibor's review; other catalogues carry the new msgids
untranslated.

One shared-code defect surfaced while wiring the menu item
and is fixed in its own commit: Mute / Unmute, Find Text in
Recording Subtitles, Recording Playback Speed, Normal Speed,
Save Subtitle Transcript and Save Recording Excerpt carried
menu ids (5341, 5343..=5347) inside the audio-track id range
the v0.4.71 dispatch checks first, so choosing any of them
was read as an audio-track selection and its own command
never ran. The equalizer item and the six renumbered items
now sit outside both dynamic track ranges (5380..=5386), and
a unit test guards every Playback menu id against the ranges
and against duplicates.

## Mac live check (2026-12-19)

Release build, scratch `HOME` (no real config existed on this
Mac to back up; the scratch config path is in the log), the
0136 generated MKV served over local HTTP, Homebrew libmpv
0.42.0, VLC.app libVLC 3.0.24, the dialog driven through the
accessibility tree.

- Dialog: Enable equalizer checkbox (focused on open),
  Preset popup, Preamp and ten band sliders whose
  descriptions carry name and value ("60 Hz band,
  6 decibels"), the status line, and Reset / OK / Cancel all
  present. The first Mac check found Tab stuck on Preset:
  the sliders do not take keyboard focus on macOS
  (wx/NSSlider: even `set_focus` on a slider falls back to
  the checkbox), and accessibility increment/decrement
  adjust a slider by 2 decibels (a twentieth of the range).
  Fixed before release, mirroring the Python edition
  (2ddf484d): the dialog owns Tab/Shift-Tab with an explicit
  focus ring (Enable, Preset, Preamp, the ten bands, Reset,
  OK, Cancel, wrapping both ways), focuses sliders through
  Cocoa `makeFirstResponder:` on macOS (typed
  `objc_msgSend` aliases; a variadic call puts the argument
  on the stack on arm64 and killed the app on the first Tab
  to a slider, found live and fixed), and steps arrows by
  one decibel (PageUp/PageDown five, Home/End to the ends)
  on every platform, feeding the same preview/status
  handlers. Live re-check on the release build, scratch
  `HOME`, VLC backend, dialog driven by real key codes
  through the accessibility tree: 16 Tabs walked the full
  ring back to Enable, Shift-Tab from Enable wrapped to
  Cancel then OK, Tab wrapped forward to Enable again;
  Preamp Right/Up/Left stepped 0, 1, 2, 1, PageUp/PageDown
  6 then 1, Home -20, End 20, Down 19, 60 Hz Right 1, with
  the preset turning Custom and the status line following;
  Escape after a previewed change left the config file
  byte-identical (MD5 `56efe8b53523c933d4e71cdc5d52c4b5`
  before and after, playback paused so the bookmark save
  could not move it) and reopening showed Flat at zero;
  a keyboard-only OK (Preamp Right twice, 60 Hz Right
  once, Tab to OK, Space) persisted exactly
  `{"bands_db": [1.0, 0.0, ...], "enabled": true,
  "preamp_db": 2.0, "preset": "Custom"}`. Escape cancels
  from Enable, Preset and the sliders; after arrow keys on
  the Preset popup the first Escape closes the popup menu
  (native), the second cancels. The player volume and seek
  sliders still do not take Tab focus on macOS; that is
  pre-existing, outside this dialog, and unchanged.
- MPV: the log confirmed playback ("MPV playback confirmed:
  vo libmpv, video 640x360"). Choosing Bass boost switched
  the equalizer on, set the exact curve, and the status read
  "Equalizer on. Preset: Bass boost. Preamp -2 decibels."
  with no refusal note. Raising the 60 Hz band to 7 and the
  preamp to -3 live turned the preset Custom; OK persisted
  exactly `{"bands_db": [7.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0,
  0.0, 0.0, 0.0], "enabled": true, "preamp_db": -3.0,
  "preset": "Custom"}`. Previewing Rock, then Dance, and
  cancelling restored the opening curve on reopen, with the
  config file byte-identical across one cancel cycle.
  Disabling persisted `enabled: false` with the curve kept.
  After an app restart the persisted Custom curve was back
  in the dialog and playback confirmed with no refusal
  announcement. An engine probe against Homebrew libmpv set
  the exact `af` lavfi string for that curve before load and
  read it back from the `af` property, changed it live to
  the Rock chain and read that back, then detached with an
  empty string and read back empty, playback advancing
  throughout.
- Menu ids: Mute / Unmute flipped its menu check mark and
  back while the audio track choice stayed on English
  audio; Find Text in Recording Subtitles, Recording
  Playback Speed and Normal speed opened no dialog and
  changed no track. The v0.4.71 id collision is gone live,
  not only in the unit test.
- VLC: the first run announced the truth in the dialog
  ("The basic player cannot apply it; it will apply with
  VLC or MPV"), because a system VLC.app libVLC never
  loaded from this app on macOS: it depends on
  `@rpath/libvlccore.dylib` with no rpath of its own, and
  its plugins are on no default search path, so instance
  creation failed and every VLC-backend play fell back to
  the basic player. Fixed in its own commit (preload the
  sibling core library, derive `VLC_PLUGIN_PATH` from the
  loaded candidate's layout, with a layout unit test).
  After the fix, playback position advanced with the audio
  track choice published, Bass boost applied with no
  refusal note, a Soft preview cancelled back to Bass
  boost, disabling read "Equalizer off.", and Flat stayed
  enabled at all-zero gains (the detach path) and persisted
  as such. A probe against the VLC.app library found all
  six equalizer symbols, band count 10, and every
  set-preamp, set-amp, set-equalizer and detach-NULL call
  returned 0 while playing. One correction from that
  probe: libVLC's actual band centres are 31.25, 62.5,
  125, 250, 500, 1000, 2000, 4000, 8000 and 16000 Hz, not
  the 60..16000 Hz labels above; the labels are the shared
  curve labels both editions and the MPV chain use, and
  relabelling is a Brandon/Tibor decision, not done here.
- Equalizer sliders now use natural keys (own commit), so
  Up/Right raise the gain on Windows instead of a native
  trackbar lowering it for Up.
- Gates rerun after both fixes: fmt clean; clippy
  --locked --workspace --all-targets -D warnings clean;
  cargo test --locked --workspace: 714 passed / 0 failed /
  5 ignored (713 plus the plugins-layout test). Rerun again
  after the keyboard fix: fmt and clippy clean, 715 passed
  / 0 failed / 5 ignored (714 plus the slider-key step
  test).

## Windows live check (2026-12-19, DeskNasBox)

Release build from the v0.4.72 checkout (`cargo build
--release -p iptv-app`; the build user's cargo config points
at a missing sccache, so the wrapper was overridden for this
build only), staged beside the shinchiro libmpv-2.dll and the
bundled libVLC pair and plugins from the v0.4.71 dry-run
package (no libmpv-2.dll anywhere on F:; the copy used was
the one already in `C:\Temp\iptv0471`). The drive ran in the
interactive console session with the profile environment
redirected to the build user's scratch profile, so the real
admin config was never touched (its hash was identical
before and after); the scratch config was backed up before
and restored after, SHA256
`9C3EF098B7FAA7CE26CFC76DDADD7043A37C3F3C9E0160B3CF72D5D78F44043A`
both times. The same 0136 test MKV streamed from the Mac
over HTTP; the player was muted after each start. 71
automated checks, 0 failures, across both engines.

- Playback: VLC showed position `0:00 / 10:30` advancing
  with three audio-track choices; MPV logged "MPV playback
  confirmed: vo gpu-next, video 640x360" on every start.
  No equalizer refusal was announced under either engine.
- Dialog: a real mouse drive of Playback > Equalizer...
  (menu item 27, id 5380) opened it, as did the menu
  command in the scripted legs. Enable equalizer checkbox
  (focused on open), Preset combo, Preamp and ten band
  trackbars (range -20..+20), the status line, and Reset /
  OK / Cancel all present. MSAA names carry band and value
  exactly as designed: "Preamp, -2 decibels", "60 Hz band,
  6 decibels" (role slider), updating live with the curve;
  the combo reads name "Preset", value "Flat". (UIA Name is
  empty for the trackbars; MSAA is the layer that carries
  the spoken name here.)
- Tab order: Enable, Preset, Preamp, the ten band sliders
  in frequency order, Reset, OK, Cancel, then wrapping to
  Enable; Shift-Tab from Enable wraps to Cancel. Unlike
  macOS, every slider takes keyboard focus on Windows.
- Arrows (the natural-keys fix, live): on the preamp slider
  Up raised -2 to -1 and Down lowered it back; on the
  60 Hz band Right raised 6 to 7, Left lowered it, and Up
  raised it to 7. A native trackbar would have lowered the
  gain for Up. Preset Down/Up on the closed combo and
  type-ahead (B for Bass boost) both work.
- Both engines, same sequence: Bass boost switched the
  equalizer on with the exact curve (preamp -2, bands
  6,5,4,2,0,0,0,0,0,0) and status "Equalizer on. Preset:
  Bass boost. Preamp -2 decibels."; Reset zeroed every
  slider (VLC leg); raising the 60 Hz band to 7 and
  dropping the preamp to -3 turned the preset Custom; OK
  persisted exactly `{"bands_db": [7.0, 5.0, 4.0, 2.0, 0.0,
  0.0, 0.0, 0.0, 0.0, 0.0], "enabled": true, "preamp_db":
  -3.0, "preset": "Custom"}` and the main status read
  "Equalizer on. Preset: Custom. Preamp -3 decibels."
- Cancel: previewing Rock, then Cancel (button, VLC leg)
  or Escape (MPV leg), restored the Custom curve on
  reopen; the persisted `equalizer` key was identical
  before and after each cancel cycle (the only config
  change in the cycle was the app adding an empty
  `playback_bookmarks` key, unrelated to the dialog).
- Restart and disable: after an app restart under each
  engine the persisted Custom curve was back in the dialog
  with playback confirmed and no refusal; disabling
  persisted `enabled: false` with the curve kept, and a
  reopen showed it disabled at the same gains.
- Observed, not fixed: while the Preset combo has focus,
  Alt+R and Alt+C go to the combo's type-ahead (Alt+R
  previewed Rock) instead of the Reset/Cancel mnemonics.
  Tabbing to the buttons and pressing Space works, as do
  the mnemonics from other controls. Whether to drop or
  move those mnemonics is a Brandon/Tibor call.

## Gates

- fmt clean; clippy --locked --workspace --all-targets
  -D warnings clean; cargo test --locked --workspace:
  713 passed / 0 failed / 5 ignored (705 at v0.4.71 plus
  seven new equalizer tests in iptv-core covering defaults,
  config round-trip, malformed and fractional config
  normalization, preset naming, the MPV filter string and
  band labels, plus the Playback menu id guard in iptv-app).
- tools/check-help-topics.py: 29 F1 topics, 14 guides, ok.
- Every po catalogue passes msgfmt --check. The local build
  warns that patois-build cannot find msgfmt on this Mac, so
  catalogue compilation itself is CI evidence, as before.

## Not covered

- Mac Tab access to the player volume/seek sliders: the
  equalizer dialog's sliders are Tab-reachable after the
  keyboard fix above, but the player window's volume and
  seek sliders still do not take keyboard focus on macOS
  (the same wx/NSSlider behaviour). VoiceOver adjustment
  works through the accessibility actions. Fixing the
  player sliders is a separate slice, not made here.
- Screen-reader behaviour itself (JAWS/NVDA announcements,
  slider value speech) was not driven here. Tibor's JAWS/NVDA
  pass and Hungarian review are the evidence for that layer,
  as agreed on PR #217.
- The MPV lavfi chain replaces the whole `af` property; the
  app sets no other audio filters today, so nothing is lost,
  but a future filter feature must compose with this chain.
- Wayland still has no live compositor evidence, as before.
