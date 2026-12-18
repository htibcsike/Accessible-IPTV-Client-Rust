# 0133 — Rust half of the 2026-12-17 fix list: Hungarian lag, ffmpeg and focus classes

Brandon's instruction, after the Python test run of
2026-12-17: "Fix the following: Make sure rust version too."
The Python half shipped as v1.152.18. This note records the
Rust-edition check of the same three failure classes and
the one real defect it found, released as v0.4.68.

## Full suite in the corrected environment

Mac, login shell (Homebrew ffmpeg 9.1 and mpv 0.42.0 on
PATH), at fd13a07 (v0.4.67 plus validation 0132):

- `cargo test --workspace`: 700 passed, 0 failed,
  5 ignored. The 5 ignored are the audit and scale benches
  in iptv-core's integration tests, ignored by design.
- After the fix below: `cargo fmt --all -- --check` clean,
  `cargo clippy --workspace --all-targets -- -D warnings`
  clean, `cargo test --workspace` again 700 passed,
  0 failed, 5 ignored.

## Class 1: Hungarian release-note gates — one real defect, fixed

Python's gates caught 8 untranslated Hungarian release-note
entries. Rust has no separate release_notes catalogue; the
What's New bullets live in the merged patois catalogue
`crates/iptv-app/po/<lang>.po`, and the existing gate
(`bundled_catalogues_cover_shipped_languages`) only checks
catalogue size and two sample strings, so a per-language
lag is invisible to it.

Measured with gettext's msgattrib: every shipped language
carries 37 genuinely untranslated entries (recent strings
no language has yet), and Hungarian carried 40. The three
Hungarian-only gaps were the responsiveness gate bullets:

- "Now-playing refresh answers to the gate and shares guide
  indexes (#109) (#115)"
- "Playlist publication yields to interaction through the
  gate's playlist lane (#107) (#112)"
- "Search scans answer to the gate ticket; result batches
  yield to interaction (#108) (#114)"

All twelve other languages had all three. Fixed in ff8426f:
the three entries are translated in hu.po in the
catalogue's Hungarian house style (full sentences,
trailing period, issue numbers verbatim), `msgfmt --check`
passes, hu untranslated count is back to 38 lines including
the header, level with every other language, and the first
bullet is pinned in the app test
`embedded_catalogues_translate_through_patois` next to the
existing German pin, so the gap cannot silently return.
The 8 entries Python fixed in v1.152.18 are Python-only
macOS bullets; they do not exist in the Rust catalogue,
whose What's New text is its own.

## Class 2: GUI focus — no Rust equivalent

Python's 19 focus failures came from tests that create wx
windows and assert FindFocus in an SSH session that cannot
grant window focus. The Rust suite has no such tests: the
app crate's 30 tests are logic and source-shape tests (the
one "focused row" test exercises the a11y_tree data seam,
not a widget), and `set_focus` appears only in production
code, never in a test. All 700 tests pass in a plain SSH
login session for that reason; no console-session run is
needed and no focus defect exists to fix.

## Class 3: ffmpeg environment — no defect; real-ffmpeg use proven

Python's failures were a missing ffmpeg binary and PATH in
non-login shells. Rust's ffmpeg tests are candidate-
resolution unit tests over fake files in iptv-core's
ffmpeg.rs, plus one real-encode test,
`excerpt_encodes_and_never_replaces_an_existing_output`,
which silently returns when no ffmpeg is found (Python
skips the same way). A bare pass therefore proves nothing,
so the test was run once with a logging shim named ffmpeg
at the front of PATH in the corrected environment: the
shim logged two real ffmpeg 9.1 invocations from the test
(lavfi sine source generation, then the excerpt encode to
.mkv) and the test passed. In the corrected environment
the real path is exercised, not skipped.
