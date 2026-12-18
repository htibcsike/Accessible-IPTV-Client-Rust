# 0135 - Tibor 2026-12-18: backup password prompts and guide window

Tibor Hermann reported two defects on 2026-12-18: the settings
backup password prompts did not say which password was wanted
(export, the pre-import recovery copy, and the imported backup
all read the same), and the User Guide window did not lay out
or behave as its own text documents. Both are fixed in this
release, v0.4.70. The Python client's `UserGuideDialog` and
backup flow are the spec.

## Backup passwords

`backup_password` takes a `BackupPasswordKind`
(`NewExport`, `NewRecovery`, `ExistingImport`) with
operation-specific localized titles and prompts: create a new
password for the exported backup, create a new password for
the recovery copy, or enter the existing password of the
backup being imported. New passwords confirm with a matching
second prompt ("Enter the new export password again:" /
"Enter the new recovery-copy password again:"); an existing
import password does not. Empty or mismatched input shows a
localized warning and asks again; only an explicit Cancel
abandons the workflow, and cancelling leaves current settings
untouched. Before the recovery-copy password, import explains
the verified encrypted recovery copy, where it will be saved,
and that cancelling changes nothing. Encryption, verification
and restore checks are unchanged. Six new strings carry
Hungarian translations in `hu.po`; the other locales and
`iptv-app.pot` carry them with empty `msgstr` per convention.

## User Guide window

- Layout: sizer columns, Topics proportion 1 and guide text
  proportion 3, a Find row below, minimum size 520x380,
  word wrap on the guide text. Labels sit immediately before
  their controls so MSW names them aloud; the status carriers
  stay hidden as in the main window.
- The guide text is `TextCtrlStyle::Rich2`, like Python, so
  caret offsets equal string offsets on Windows. A plain edit
  counts each line break twice, which made section and Find
  jumps land early by one character per preceding line.
- Tab order is Topics, Guide text, Find, Find Next, Close.
  The button is labelled Find Next (not Find) and a Close
  button hides the window; both strings already had Hungarian
  entries.
- Arrowing through Topics moves the text to that section
  without taking focus; Enter or double-click goes into the
  text. Returning focus to Topics selects the section the
  caret is in, without moving the caret.
- Ctrl+F focuses Find and selects its text. Enter in Find,
  Find Next and F3 walk matches forward from the selection
  end; Shift+F3 walks backward from the selection start; both
  wrap. The search itself is `find_guide_match` in iptv-core,
  folding case length-preservingly (Turkish I pairs included)
  so offsets index the original text. F1 returns to
  "Using this guide". Reopening the guide with unchanged text
  restores caret and section; contextual topics keep the
  contents selection in step via `move_caret`.
- Bindings live in `bind_guide_events` / `bind_guide_keys`
  (clippy line limit). The patch's test-only addition of
  `EXPORT_SETTINGS` / `IMPORT_SETTINGS` to
  `menu_radio_ranges_do_not_swallow_named_items` is kept: it
  pins ids 5199/5200 outside the player, engine, language,
  announce and recording-format radio ranges, the same
  regression class as the ids already listed.

## Tests

New test `find_guide_match_walks_and_wraps` in iptv-core
pins forward/backward walking, wrap at both ends, case
folding, no-match and empty query.

Mac, at the release head:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`:
  clean.
- `cargo test --workspace`: 702 passed, 0 failed,
  5 ignored (baseline at v0.4.69: 701 passed; the one new
  test is the guide-match pin above).

## Not covered

Windows runtime behaviour with JAWS (guide layout, Rich2
caret landing, tab order, password dialogs spoken) is not
verified here; that remains Tibor's and Brandon's check on
the published Windows build.
