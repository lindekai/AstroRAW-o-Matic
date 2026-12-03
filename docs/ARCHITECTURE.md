# Architecture

## Workspace crates

```
AstroRAW-o-Matic (Cargo workspace)
├── crates/astroraw-models   // shared data types, no logic
├── crates/astroraw-core     // engine: RAW in, FITS out
├── crates/astroraw-cli      // CLI frontend
└── crates/astroraw-gui/     // Tauri + Svelte GUI frontend
    ├── frontend/            //   Svelte app
    └── src-tauri/           //   Rust backend (Tauri commands)
```

---

## astroraw-models

Pure data types. No I/O, no logic. Shared by core and all frontends.

- `SessionMetadata` // the session JSON schema (v1.1)
- `FitsHeader` / `FitsHeaderRecord` / `FitsValue` // FITS header representation
- `RawMetadata` // metadata extracted from RAW EXIF
- `FrameType` // Light / Dark / Flat / Bias
- `EquipmentMetadata`, `CameraMetadata`, `LocationMetadata`

---

## astroraw-core

The engine. No CLI or GUI dependencies.

### raw::reader
Reads Canon CR2 files using `rawler` (Bayer pixel data, 14-bit) and
`kamadak-exif` (EXIF metadata). Returns `RawMetadata` + `RawPixelData`.

Bayer-Pattern-Berechnung: `shift_bayer_pattern()` ermittelt das effektive
Muster nach dem rawler-Crop. Canon 600D bei Crop (152, 56) → **GBRG**.
Nicht ohne neuen Siril-PCC-Test ändern.

### metadata::resolver
Merges four metadata sources into one `FitsHeader` + warning list.

Priority chain:
1. `file_overrides[filename]` in session JSON
2. session-level JSON fields
3. RAW EXIF (`RawMetadata`)
4. hard defaults

Warnings (shown by CLI as `[WARN]` and in the GUI as ⚠) include e.g. a missing
`INSTRUME`/`ISOSPEED`, an unknown Bayer pattern and **`FOCALLEN` taken only from EXIF**
(on a telescope the camera usually reports a bogus lens, e.g. 50 mm via T-ring).

### fits::writer
Writes a FITS 2880-byte-block-aligned file from a `FitsHeader` + `RawPixelData`.
- Mandatory header block
- Data block (16-bit big-endian integers, Bayer mosaic)
- Pad to block boundary
- **Kein BZERO/BSCALE** — Canon 14-bit (0..16383) passt in signed 16-bit
- **PEDESTAL=2046** — Siril subtrahiert Schwarzpegel vor Debayering
- **Header-Karten sind reines ASCII** (`to_fits_ascii()`): Umlaute/µ/°/Griechisch werden
  transliteriert (ö → oe, µ → u, ° → deg, α → a), Rest → `?`. Apostrophe in String-Werten
  werden verdoppelt (`'Barnard''s Loop'`). Lange Werte werden erst nach der Umwandlung
  gekürzt (kein Schnitt mitten in einem UTF-8-Zeichen). Tests in `fits/writer.rs`.

### session::loader
Reads and deserializes a session JSON file into `SessionMetadata`.

### session::validator
Checks a `SessionMetadata` for missing or suspicious fields. Returns a `ValidationReport`.

### Top-level API
- `collect_raw_files(path, recursive)` // enumerate supported RAW files
- `convert_single(path, request)` // convert one file, return `ConvertResult`
- `convert_batch(request)` // convert many files, return `BatchSummary`
- `load_session_file(path)` // load session JSON

---

## astroraw-cli

Thin layer. Parses `clap` args, builds a `ConvertRequest`, calls the engine, renders output.

### Subcommands
- `convert` // batch or single file conversion
- `inspect` // print RAW metadata (human or JSON)
- `validate` // check session JSON

### Exit codes
- `0` // success
- `1` // one or more errors (files failed, invalid JSON, etc.)

---

## astroraw-gui

Tauri + Svelte GUI. Uses `astroraw-core` directly via Tauri commands — no subprocess.

### Svelte components
- `App.svelte` // root layout, toolbar, drag & drop zone
- `SessionForm.svelte` // session metadata form with EXIF pre-fill
- `FileList.svelte` // file list with add/remove/clear, folder support
- `ConvertPanel.svelte` // output dir, overwrite toggle, convert button
- `ResultsPanel.svelte` // conversion results display
- `HelpDialog.svelte` // help modal DE/EN, 6 tabs incl. About
- `Footer.svelte` // version, Dark Matters link, author

Version shown in footer and About tab is read at runtime via `getVersion()` (from
`tauri.conf.json`) – never hardcode it.

### Theme (light / dark)
- `frontend/src/theme.css` // all colors as `--c-*` variables, one dark and one light palette.
  **No hardcoded colors in components** – add a token to both palettes instead.
- Default *Auto*: follows `prefers-color-scheme`. `data-theme="light|dark"` on `<html>` forces a variant.
- `frontend/src/lib/theme.js` // `loadTheme` / `applyTheme` / `nextTheme`, persisted in
  `localStorage` (`astroraw.theme`), also sets the native window theme
  (`getCurrentWindow().setTheme`, capability `core:window:allow-set-theme`).
- Applied in `main.js` before mount to avoid a flash; toggle button in the toolbar (`App.svelte`).

### Version sync Rust ↔ npm (important)
The Tauri CLI aborts the build if Rust crates and npm packages differ in major/minor
(`tauri` ↔ `@tauri-apps/api`, `tauri-plugin-dialog` ↔ `@tauri-apps/plugin-dialog`,
`tauri-plugin-opener` ↔ `@tauri-apps/plugin-opener`). The npm packages are pinned with `~`
and `Cargo.lock` is committed. When updating Tauri crates, update the npm packages to the
same minor version.

### Tauri commands (src-tauri/src/commands.rs)
- `convert_files` // calls `astroraw-core::convert_batch()`
- `inspect_file` // calls `astroraw-core::read_metadata()`
- `pick_folder` // native folder picker dialog
- `load_session` / `save_session` // JSON read/write via tauri-plugin-dialog

---

## Data flow (convert)

```
CLI args + session.json   OR   GUI form + file list
        │                              │
        ▼                              ▼
  ConvertRequest ─────────────────────►
        │
        ├─► collect_raw_files()
        │         │
        │         ▼
        │   [path, path, ...]
        │
        └─► convert_batch()
                  │
                  for each file:
                  │
                  ├─► RawReader::read_metadata()  →  RawMetadata (kamadak-exif)
                  ├─► RawReader::read_raw_bayer()  →  RawPixelData (rawler)
                  ├─► MetadataResolver::resolve()  →  FitsHeader + warnings
                  └─► FitsWriter::write()          →  .fits file
```

---

## Metadata priority (detailed)

For each output field, the resolver walks this chain and takes the first non-None value:

| Priority | Source |
|----------|--------|
| 1 | `session.file_overrides[filename].field` |
| 2 | `session.field` |
| 3 | EXIF extracted from RAW file |
| 4 | Hard default (documented per field) |

---

## FITS format details

- BITPIX = 16 (signed 16-bit integers)
- RAW Bayer pixel values stored as-is (no demosaicing)
- Kein BZERO/BSCALE — Canon 14-bit passt ohne Offset in signed 16-bit
- Kein ROWORDER — verursacht Bild-Flip und Bayer-Pattern-Verschiebung in Siril
- All header blocks aligned to 2880 bytes
- END card always present
- HISTORY record added by default
- 62 N.I.N.A.-kompatible Keywords (Mandatory, Software, Belichtung, Kamera,
  Bayer/Pixel, Teleskop/Mount, Standort, Zielobjekt, Filter, Fokussierer,
  Rotator, Wetter, WCS)
