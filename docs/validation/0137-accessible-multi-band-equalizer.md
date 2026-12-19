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

## Mac live check (pending)

Not yet run when this note was written. To append: VLC and
MPV playback with a preset audibly changing the sound, the
MPV `af` chain read back, Cancel restoring the opening
curve, and persistence across an app restart.

## Windows live check (pending)

Not yet run when this note was written. To append, following
the v0.4.71 precedent (Brandon's config backed up before and
restored byte-identical after): dialog tab order, slider
names and values, preset selection, Cancel restore, under
both engines.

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

- Screen-reader behaviour itself (JAWS/NVDA announcements,
  slider value speech) was not driven here. Tibor's JAWS/NVDA
  pass and Hungarian review are the evidence for that layer,
  as agreed on PR #217.
- The MPV lavfi chain replaces the whole `af` property; the
  app sets no other audio filters today, so nothing is lost,
  but a future filter feature must compose with this chain.
- Wayland still has no live compositor evidence, as before.
