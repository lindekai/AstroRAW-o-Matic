# Changelog

All notable changes to AstroRAW-o-Matic will be documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
Versioning follows [Semantic Versioning](https://semver.org/).

---

## [Unreleased]

### Docs
- HANDOVER.md auf Stand v0.4.1 inkl. Release-Prozess und Stolperfallen
- Benutzerhandbuch DE/EN: Download/Homebrew, Ordner-Button, Hell/Dunkel, FOCALLEN-Warnung, Umlaute im Header
- LICENSE_NOTES: `rawler` ist LGPL-2.1 (nicht MIT) – offener Punkt
- `examples/session_skywatcher_200pds.json`, `tools/siril_render.ssf`, `tools/README.md`

---

## [0.4.1] // 2026-12-03

### Added
- GUI: heller und dunkler Modus. *Auto* (Standard) folgt der Systemeinstellung, der Umschalter in der Toolbar wechselt Auto → Hell → Dunkel; die Wahl wird gespeichert, die Fenster-Titelleiste wechselt mit

---

## [0.4.0] // 2026-12-03

### Added
- Folder picker und Ordner-Drag & Drop in der GUI (rekursiver CR2-Scan)
- Dark Matters Logo als App-Icon (im Release-Build sichtbar)
- N.I.N.A. Bridge Plugin Scaffold (C#): Plugin.cs, BridgeService.cs, MetadataBuilder.cs
- N.I.N.A.-kompatibles FITS-Header-Set (62 Keywords, alle Gruppen)
- N.I.N.A. Plugin UI Preview und WPF Settings View (PluginOptionsView.xaml)
- Homebrew Formula (`Formula/astroraw-o-matic.rb`) mit Auto-Update im Release-Workflow
- GitHub Actions Release-Workflow für Cross-Platform-Builds (macOS arm64/x86_64, Linux, Windows)

### Added (Warnungen)
- Warnung, wenn `FOCALLEN` nur aus dem EXIF stammt (am Teleskop meist falsch, z. B. 50 mm über T-Ring)

### Fixed
- CLI zeigt Warnungen jetzt auch bei erfolgreicher Konvertierung (vorher nur, wenn eine Datei fehlschlug)
- BZERO=32768 entfernt — Canon 14-bit RAW (0..16383) passt in signed 16-bit ohne Offset
- ROWORDER entfernt — verursachte Bild-Flip und Bayer-Pattern-Verschiebung in Siril
- clearAll() in der GUI synchronisiert korrekt zurück zu `selectedFiles` im Parent
- FITS-Header sind jetzt garantiert reines ASCII (FITS-Standard): Umlaute aus GUI-Eingaben werden transliteriert (ö → oe, µ → u, ° → deg …), `µm` in Kommentaren durch `um` ersetzt
- Apostrophe in String-Werten werden verdoppelt (`Barnard''s Loop`) – vorher kaputter Header
- Kein Absturz mehr bei langen Header-Werten mit Nicht-ASCII-Zeichen (Schnitt mitten im UTF-8-Zeichen)
- Homebrew-Formula: `cargo install` statt `cargo build` mit `std_cargo_args` (ungültige Flags), Test prüft die Versionsnummer

### Maintenance
- CI green again: `cargo fmt`, all clippy findings fixed (`-D warnings`), unused dependencies removed
- Minimum Rust version is now 1.87
- Release-Workflow: eine Draft-Release für alle Jobs (keine doppelten Drafts mehr), Release Notes aus dem CHANGELOG
- Release-Workflow: macOS-Intel-Builds als Cross-Build auf `macos-latest` (`macos-13`-Runner abgeschaltet)
- Release-Workflow: Homebrew-Job pusht auf `main` statt aus detached HEAD, URL/SHA-Update funktioniert auch nach dem ersten Release
- Tauri-npm-Pakete an die Rust-Crates angeglichen (`@tauri-apps/api` 2.13, `plugin-dialog` 2.9, `plugin-opener` 2.7) – die Tauri-CLI bricht sonst den Build ab

### Docs
- HANDOVER.md für Session-Kontinuität bei Wechsel auf andere Rechner

---

## [0.3.0] // 2026-05-17

### Fixed
- **Critical**: Bayer pattern now correctly computed for cropped sensor area.
  Canon 600D crop at (152,56) yields GBRG, not RGGB as previously assumed.
  Photometric color calibration in Siril now matches CR2 direct import (< 3% deviation).
- PEDESTAL keyword added so Siril correctly subtracts black level before debayering.
- FITS string values no longer truncated (DATE-OBS, SWCREATE complete).
- APERTURE omitted when EXIF returns 0 (manual lenses).
- Crop of optical black sensor borders now applied correctly.

### Added
- FOCRATIO and APTDIA keywords in FITS header.
- WB coefficients in FITS header (CBLACK_R/G/B).
- Tauri + Svelte GUI scaffold with session form, file list, convert panel.
- Drag & drop from macOS Finder in GUI.
- JSON load/save via GUI toolbar with configurable filename pattern.
- Session date/time fields with EXIF pre-fill on file drop.
- Filter datalist: UV/IR, DNB, Halpha, OIII, SII, LRGB.

---



## [0.2.0] // 2026-05-16

### Added
- `rawler` integration: real Canon CR2 Bayer pixel extraction (14-bit, RGGB)
- Black/white levels from rawler written to FITS header (BLACKLVL, WHITELEV)
- As-shot white balance coefficients in FITS header (CBLACK_R, CBLACK_G, CBLACK_B)
- Automatic crop of optical black sensor borders (crop_area)
- `date_obs` override via `--date-obs` CLI, session JSON and `file_overrides`
- Bayer pattern sourced directly from rawler CFA data

### Fixed
- FITS string values no longer truncated (DATE-OBS, SWCREATE now complete)
- APERTURE omitted when value is 0 (manual lenses / missing EXIF)
- Stride mismatch between FITS header and pixel data (caused stripes) resolved

### Changed
- `read_raw_bayer()` returns real pixel data instead of zero-filled placeholder
- Metadata resolution happens after pixel read so rawler values flow into header
- FOCALLEN and APERTURE from session JSON override EXIF

---

## [0.1.0] // 2026-05-15

### Added
- Initial project structure (Cargo workspace)
- `astroraw-models`: shared data models // `SessionMetadata`, `FitsHeader`, `FrameType`, `RawMetadata`
- `astroraw-core`: engine // RAW EXIF extraction, metadata resolution, FITS 16-bit writer
- `astroraw-cli`: CLI // `convert`, `inspect`, `validate` subcommands
- Session JSON schema v1.0
- Metadata priority chain: file override > session JSON > RAW EXIF > defaults
- Bayer pattern inference for Canon cameras
- Astro-mode FITS header with full set of standard and astro-specific keywords
- Per-file metadata overrides via `file_overrides` in session JSON
- Dry-run mode for `convert`
- Batch directory conversion with optional recursion

### Known limitations
- Only Canon CR2 tested; CR3/NEF/ARW pending
