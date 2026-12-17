# 0129 — Python v1.152.14 parity, issue #216 closure

GitHub issue #216 (Forgejo #112). The implementation rollout
closed with Slice C (v0.4.58, validation 0128) on 2026-12-07, but
the issue stayed open and the work was never re-verified against
current main. On 2026-12-17 Brandon directed the parked issue be
worked to completion. This note records the closure pass at main
`a515d63` (post-v0.4.64).

## State found

Every row of the implementation checklist in the issue thread is
covered by Slices A, B and C (v0.4.56, v0.4.57, v0.4.58; evidence
0126, 0127, 0128) and the fourth-round section of
docs/feature-parity-audit.md records the same. No unimplemented
checklist row remained. The two items the rollout left open are
owner evidence, not implementation work: owner-heard NVDA
acceptance (issue #86 lane, ADR 0004) and physical receiver
verification (all receiver evidence in the slices is synthetic).
The Slice B recorded divergences (minimal HLS relay next to
Python's full relay ladder, one-attempt frozen-receiver recovery,
speech-only MPV observations, `cast_is_active` refusal sites)
stand as documented residuals for future field-driven work, as
recorded in 0127 and the ledger; they are not open #216 items.

## Re-verification at current main (Mac, 2026-12-17)

- `cargo fmt --all --check`: clean.
- `cargo clippy --locked --workspace --all-targets -- -D warnings`:
  clean.
- `cargo test --locked --workspace`: 686 passed, 0 failed,
  5 ignored.
- Playlist parity gate (`tools/check-playlist-parity.py` against
  a Python checkout pinned at 64efe0f, v1.152.14): PASS.
- Help topics gate (`tools/check-help-topics.py`): ok, 29 F1
  topics, 14 guides.
- Releases: v0.4.56, v0.4.57 and v0.4.58 exist on Forgejo; the
  current release v0.4.64 carries the identical 7-asset set
  (three archives, three `.minisig` pairs, `update-manifest.json`)
  on GitHub and Forgejo.

## Fixed in this pass

The generated `.github/workflows/macos-release.yml` (the macOS
leg for the Forgejo Mac runner) had gone stale against
`release.yml`: it was missing all three FFmpeg steps the Slice A
and Slice C work added to the canonical workflow. Without the
install step its Gates step fails on the RAOP session test, which
spawns ffmpeg; without the bundle and verify steps it would ship
a DMG with no bundled FFmpeg, breaking Slice A item 1 (bundled
executable-relative FFmpeg) on that route. Regenerated with the
three steps mirrored from `release.yml`: Install ffmpeg (macOS),
Bundle FFmpeg (macOS) with the pinned eugeneware/ffmpeg-static
b6.1.1 SHA-256, and Verify bundled FFmpeg (macOS). The bundle and
verify commands were exercised locally on the Mac: the pinned
checksum matches and the downloaded binary runs under `env -i`.
No app code changed, so no new release was cut; v0.4.64 remains
current and the fixed workflow applies from the next dispatch.

## Closure

With the checklist fully covered and current main re-verified,
issue #216 is closed. The remaining evidence items continue to
live where the rollout put them: NVDA acceptance in the issue
#86 lane under ADR 0004, and physical receiver verification as
field evidence when hardware is in reach.
