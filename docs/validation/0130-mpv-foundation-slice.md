# 0130 — Optional embedded MPV: foundation slice (spec 0008)

GitHub issue #126, PR #217 (the spec), released as v0.4.65.
htibcsike proposed the backend and wrote the spec; on
2026-12-17 he clarified he cannot implement the foundation
himself and asked Brandon to lead it, offering code review,
Windows keyboard and JAWS/NVDA testing, and Hungarian
localisation once it exists. Brandon approved implementing
the foundation slice exactly as the spec and his six PR #217
answers scope it.

## What shipped

- `iptv-core`: `PlayerBackend` value type and the
  `internal_player_backend` config key (default `"vlc"`).
  Absent, null, malformed or unrecognized values mean VLC, so
  existing configs and imported Python configs behave as
  before. Settings backup round-trips the key with the rest of
  the config JSON (no allowlist exists to update).
- New crate `iptv-mpv`: the native libmpv adapter, isolated
  behind a safe surface like `iptv-vlc`. libmpv is dlopen'd at
  first use and never bundled; the library is runtime-provided
  (app directory first, then the OS loader's search, then the
  Homebrew locations on macOS). The client API major version
  must be 2 and every mandatory symbol must resolve, or the
  load fails as incompatible. Failures are classified
  Unavailable / Incompatible / Native per spec section 4.2,
  with sanitized messages. Deterministic init options: no user
  config, no scripts, no native key bindings, no terminal, no
  IPC, video output `null` (audio-first slice), `volume-max`
  200 to match the app slider. Commands run on the caller's
  thread (the app serializes them on its MPV ops worker); a
  dedicated event thread reduces the native event stream into
  a snapshot (start confirmed only at PLAYBACK_RESTART, pause
  and cache-pause from observed properties, end-file reasons
  mapped to Ended / Stopped / Error). Headers travel as the
  user-agent property plus an `http-header-fields` node array,
  so comma-bearing values (cookies) survive intact.
- `iptv-app`: an Options submenu "Built-in Playback Engine"
  (radio: VLC (default) / MPV (experimental), ids 5233–5234,
  outside every existing radio range; the range test covers
  it). The choice saves with rollback on failure
  (`set_and_save_checked`), applies to the next accepted play
  only, and never reloads the current channel. Play dispatch:
  an MPV play never waits for libVLC and never parks in
  `pending_play`; loads and stops serialize on an MPV ops
  worker mirroring the VLC transport; retries and rollovers
  return to the MPV engine; stop, settle, pause (absolute, not
  a toggle), volume and mute route to MPV while it owns the
  session; the fallback poll and the seek paths are gated so
  no control can land on the idle basic player; provider
  connection accounting treats a pending MPV stop like a
  pending VLC stop; the engine releases off the UI thread at
  exit, as VLC's does. Live history records only on the
  engine's own confirmed start, the same rule as the other
  engines. libVLC's path is byte-for-byte the old behaviour:
  the VLC settle gate, the load block and the fallback are
  unchanged inside their branches, and libVLC is not even
  warmed at startup when MPV is the saved backend.

## The explicit-failure rule

MPV selected but unusable never falls back silently. A
terminal failure (platform gate, library absent, incompatible
API or symbols) ends the session at once — no recovery retries
against a missing library — and the status line says why and
names the way back: "Choose VLC under Options, Built-in
Playback Engine, to use the standard player." A native load
refusal feeds the session's ordinary bounded recovery, still
on MPV. The VLC initial-load fallback to the basic player is
not reachable from the MPV path.

## Platform scope

Windows is the target platform for this slice. On other OSes
the engine submenu shows MPV disabled and `MpvEngine::new`
fails as Unavailable before any library is touched, so the
macOS test suite exercises the unavailable path
deterministically. Embedded video is out of this slice: the
engine runs with the null video output (audio and direct HTTP
playback); a verified native video surface is a follow-up.

## Deferred, with reasons

- Audio track enumeration/selection under MPV: spec 3.1 item
  5 allows it only with reliable publication and confirmation;
  this slice has neither wired, so the track menu honestly
  reads "Audio tracks are not available with the MPV engine
  yet" and the audio-device item stays disabled.
- Interactive seek under MPV: the seek commands report
  "Seeking is not available with the MPV engine yet" instead
  of touching another engine; the resume position still
  applies at confirmed start.
- Subtitle timing restore, the freeze watchdog, and the
  recording-queue failure case remain VLC-path behaviours;
  MPV parity there is follow-up work, not foundation.
- Native Windows playback evidence (spec test ids PLAY-1,
  NATIVE-1): no Windows libmpv exists in the build/test
  environment used here. The automated suite covers the
  adapter's state machine, header mapping, candidate paths and
  the off-Windows unavailable path. Owner-side Windows
  evidence (playback, keyboard, JAWS/NVDA) is the testing
  htibcsike offered on PR #217.

## Verification (Mac, 2026-12-17)

- `cargo fmt --all -- --check`: clean.
- `cargo check --workspace`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`:
  clean.
- `cargo test --workspace`: 697 passed, 0 failed, 5 ignored
  (baseline at v0.4.64: 686 passed, 0 failed, 5 ignored; the
  11 new tests are the config backend tests and the iptv-mpv
  unit tests). Spec test ids covered by unit tests: CFG-1
  (defaults, token round-trip, unrecognized values, save
  rollback is `set_and_save_checked`'s existing contract),
  LOAD-1's unselected-engine half (preload gate; unselected
  libmpv is never loaded) and the selected-but-unavailable
  half off Windows. LOAD-2, RACE-1/2/3, PLAY-2, A11Y-1, REG-1
  and SEC-1 rest on the mirrored VLC transport design and the
  unchanged default paths; their native Windows halves remain
  open evidence, as recorded above.
- `git diff --check`: clean.
