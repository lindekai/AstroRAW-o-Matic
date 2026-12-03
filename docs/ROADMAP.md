# Roadmap

## Fertig (v0.1 – v0.4.1)

- [x] Cargo workspace: models / core / cli / gui
- [x] EXIF-Metadaten-Extraktion aus CR2 (kamadak-exif)
- [x] rawler-Integration: echte Canon CR2 Bayer-Pixel (14-bit)
- [x] Automatischer Crop der optischen Schwarzränder
- [x] Bayer-Pattern-Berechnung für Canon 600D: GBRG (verifiziert)
- [x] PEDESTAL-Keyword für Siril-Schwarzpegel-Abzug
- [x] FITS 16-bit Writer (BITPIX=16, kein BZERO/BSCALE)
- [x] 62 N.I.N.A.-kompatible FITS-Keywords
- [x] Session JSON Schema v1.1
- [x] Metadaten-Prioritätskette (file_overrides > JSON > EXIF > Defaults)
- [x] CLI: convert / inspect / validate
- [x] Batch-Verzeichniskonvertierung (inkl. Dry-Run)
- [x] Per-Datei Metadaten-Overrides
- [x] Tauri + Svelte GUI (macOS .app, 7.9 MB)
- [x] GUI: Session-Formular mit EXIF-Vorausfüllung
- [x] GUI: Drag & Drop Dateien + Ordner (rekursiver Scan)
- [x] GUI: JSON laden/speichern mit konfigurierbarem Dateinamen-Muster
- [x] GUI: Hilfe-Dialog DE/EN (6 Tabs inkl. About)
- [x] GUI: Dark Matters Logo als App-Icon
- [x] Homebrew Formula (Formula/astroraw-o-matic.rb)
- [x] GitHub Actions Release-Workflow (4 Plattformen)
- [x] N.I.N.A. Bridge Plugin Scaffold (C#, kein Windows nötig)
- [x] Photometrische Verifikation in Siril (< 3% Abweichung, Horsehead Nebula)
- [x] v0.4.0: Release-Workflow repariert (eine Draft-Release, CLI + GUI für 4 Plattformen, Homebrew-Auto-Update)
- [x] v0.4.0: FITS-Header garantiert ASCII, Apostrophe maskiert, Warnung bei FOCALLEN nur aus EXIF
- [x] v0.4.1: GUI Hell/Dunkel-Modus (Auto folgt dem System)

---

## Offen

### Kurzfristig

- [ ] Shell-Completions (bash, zsh, fish, PowerShell)
- [ ] N.I.N.A. Plugin: echte IPlugin-Implementierung (Windows + N.I.N.A. nötig)
- [ ] N.I.N.A. Plugin: WPF-UI vervollständigen
- [ ] Lizenzfrage `rawler` (LGPL-2.1, statisch gelinkt) klären → `docs/LICENSE_NOTES.md`
- [ ] GUI-Build als CI-Job bei jedem PR (hätte den Tauri-Versionskonflikt vor dem Release gefunden)
- [ ] Release-Workflow: Node-20-Actions aktualisieren (GitHub warnt: Node 20 deprecated)

### Mittelfristig

- [ ] Canon CR3-Unterstützung
- [ ] Nikon NEF-Unterstützung
- [ ] Sony ARW-Unterstützung
- [ ] Fujifilm RAF (X-Trans Pattern)
- [ ] Fortschrittsanzeige bei Batch-Konvertierung in der GUI
- [ ] FITS-Header-Vorschau in der GUI

### Langfristig

- [ ] Optionales Debayering (für Preview / Quick-Look)
- [ ] Auto-Stretch Preview in der GUI
- [ ] Ekos / Sequence Generator Pro Integration
