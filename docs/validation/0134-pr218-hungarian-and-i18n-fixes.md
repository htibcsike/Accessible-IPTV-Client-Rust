# 0134 — PR #218: Hungarian catalogue update and the two i18n order-of-translation fixes

Tibor Hermann's PR #218 (Forgejo mirror #114) updated and
completed the Hungarian catalogue (`crates/iptv-app/po/hu.po`,
1,843 entries, 0 placeholder mismatches in the monitor
audit) and reported two code-side localization defects that
could leave English text in the interface even where a
translation exists. Both are fixed in this release, v0.4.69.

## Fix 1: menu labels translated before the shortcut is appended

`menu_label` appended the effective shortcut first
(`&Playlist Manager\tCtrl+M`) and `menu_add` looked the
combined string up; a combined string is not a catalogue key,
so any item with a configured shortcut fell back to English.
`menu_label` now translates the label first and appends the
shortcut verbatim (mnemonic rides with the label), and
`menu_add` translates only the text before a tab when handed
a pre-composed label. Default, customized and cleared
shortcuts all take the same path, since the shortcut text is
never part of the lookup.

## Fix 2: status templates translated before interpolation

`Status::set_label` looks its input up in the catalogue, but
several callers interpolated values with `format!` first, so
the result could never match its catalogue template. The
call sites now translate the template first, using `trf`
(named placeholders) where the catalogue template is named
and the new `tr_pos` (positional placeholders, filled in
order after lookup) where the catalogue template uses `{}`:

- Source loading: `{source} could not be loaded; showing its
  previous channels.` (trf)
- Player fallback: `The full player could not play this
  stream ({error}); basic player in use.` (trf)
- Catch-up download completion: `Download finished: {name}`
  (trf, the same template the recording path already used)
- Catch-up download failure (two sites) and premature
  termination: `Download failed: {}` and `Download ended
  early: {}` (tr_pos)
- Account Info checking, found in the same sweep:
  `Checking {}...` (tr_pos)

Both status surfaces and the live-region announcement read
the string `set_label` produces, so both use the localized
message. A sweep for other `set_label(&format!(...))` sites
found no others; variable-argument sites already build their
strings with `trf`.

## Tests

New test `menu_and_status_templates_translate_before_interpolation`
in iptv-app pins both orders against the real Hungarian
catalogue: the Exit and Playlist Manager menu labels with a
customized, cleared and absent shortcut, the two named
status templates, and the positional download templates.

Mac, at the release head:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`:
  clean.
- `cargo test --workspace`: 701 passed, 0 failed,
  5 ignored (baseline at v0.4.68: 700 passed; the one new
  test is the PR #218 pin above).

## Catalogue compilation

The updated hu.po is compiled and embedded by the existing
patois build step; the release workflow installs gettext on
all three OS legs (Linux apt, Windows choco with a hard
fail if msgfmt is missing, macOS brew), so the packaged
builds embed the new catalogue.
