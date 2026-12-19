# 0136 - MPV subtitle and audio track handling (PR #217 follow-up)

Tibor's two PR #217 proposals were accepted as independent
follow-ups, subtitles first. This release, v0.4.71, is the
subtitle slice: complete accessible subtitle handling when the
MPV backend is active, at parity with the libVLC path. The
multi-band equalizer follows as its own slice.

## What shipped

The `iptv-mpv` adapter gained the read-back confirmation the
0130/0131 deferral was waiting for. Track selection now goes
through libmpv's `track-list` property for enumeration and the
`sid`/`aid` properties for selection, and every set is confirmed
by a synchronous property read-back before the app treats it as
done. That one mechanism covers both in-scope items:

- Subtitle tracks: the Playback > Subtitles menu lists Off plus
  every subtitle track (title, else language), with the active
  track checked. Selecting a track, choosing Off, and cycling
  all run the confirmed set; a refused set announces "Subtitle
  track unavailable" and changes nothing. The saved subtitle
  preference is reapplied on the next playback the same way the
  VLC path reapplies it.
- Audio tracks: because the same read-back confirmation makes
  audio selection reliable, the 0130/0131 deferral is lifted.
  The track Choice and the Playback > Audio Track menu publish
  the MPV audio tracks, the saved audio preference is reapplied,
  and manual selection runs the confirmed set with the same
  refusal announcement ("Audio track unavailable").
- Subtitle timing: the stored subtitle delay is restored when
  MPV playback reaches Playing, and the Subtitle Timing dialog
  and position read-outs apply to the MPV engine through the
  `sub-delay` property, confirmed by read-back like the rest.

Spec 0008 boundaries are unchanged: libVLC stays the default
and its paths are untouched, MPV stays opt-in via
`internal_player_backend`, failures stay explicit with no
silent fallback, and live history is still recorded only on a
confirmed start. Interactive seeking under MPV stays deferred;
it is out of this slice's scope.

Two shared-code defects surfaced during live testing and are
fixed for both engines:

- The Audio Track and Subtitles submenus never filled in. The
  refresh code looked the submenus up by fixed positions in the
  Playback menu, and menu growth had silently invalidated those
  positions. The lookup now finds the submenu whose items carry
  the known item ids, which survives menu changes and language
  switches.
- Rebuilding the subtitle submenu on every selection crashed
  wxWidgets when a selection arrived while the menu was still
  open (seen under synthesized clicks on macOS). When the track
  list is unchanged, the refresh now only moves the check marks;
  full rebuilds happen on list changes only.

## Mac live check (2026-12-19)

Test file: a generated MKV with one video track, two audio
tracks ("English audio", "Hungarian audio") and two subtitle
tracks ("English subtitles", "Magyar felirat"), served over
local HTTP, played with Homebrew libmpv 0.42.0.

- An engine probe against the `iptv-mpv` adapter enumerated all
  five tracks with the right kinds, titles and selection state,
  confirmed subtitle selection 1 to 2, confirmed Off, confirmed
  audio selection 1 to 2, and confirmed subtitle delays of
  +1500, -250 and 0 ms, every set verified by read-back.
- In the app (MPV backend seeded, player window driven through
  the accessibility tree): the log confirmed playback
  ("MPV playback confirmed: vo libmpv, video 640x360"); the
  Subtitles menu published Off / English subtitles (checked) /
  Magyar felirat; the Audio Track menu published both audio
  tracks; synthesized selections moved the subtitle check
  English to Magyar to Off, with Off still checked seconds
  later, and moved the audio selection to Hungarian audio.

## Windows live check (2026-12-19, DeskNasBox)

The dry-run Windows package for v0.4.71, with the shinchiro
libmpv-2.dll (mpv 0.42.0) placed beside `iptv-app.exe`, the MPV
backend seeded in a scratch config, and the same test file
streamed from the Mac. The drive ran in the interactive desktop
session; Brandon's own config file was backed up before and
restored after, byte-identical.

- The log confirmed playback: "MPV playback confirmed:
  vo gpu-next, video 640x360".
- The Subtitles menu published Off / English subtitles
  (checked) / Magyar felirat; the Audio Track menu published
  English audio (checked) / Hungarian audio.
- Menu commands moved the subtitle check English to Magyar to
  Off. The audio track command moved the track Choice selection
  to Hungarian audio. (The Audio Track menu's radio check itself
  is applied by the native menu on a real click; a synthesized
  WM_COMMAND does not trigger it. The subtitle menu re-checks in
  app code, so it moves under both. This matches the VLC path's
  behaviour and is not an MPV difference.)

## Gates and release

- fmt clean; clippy --workspace --all-targets -D warnings clean;
  cargo test --workspace: 705 passed / 0 failed / 5 ignored
  (702 at v0.4.70 plus three new iptv-mpv tests covering track
  enumeration from a fabricated track-list tree and selection /
  delay parsing).
- The v0.4.71 release workflow was dry-run first (all platform
  legs green) before the real dispatch; the Windows package from
  that dry run is what the Windows check above ran.

## Not covered

- Screen-reader behaviour itself (JAWS/NVDA announcements) was
  not driven here and cannot be from this setup. Announcements go
  through the same status surface the VLC path uses; Tibor's
  JAWS/NVDA pass is the evidence for that layer, as agreed on
  PR #217.
- Interactive seeking under MPV remains deferred, as before.
- Wayland still has no live compositor evidence, as before.
