# AstroRAW-o-Matic // Übergabe-Dokument

**Stand: 2026-12-03** // Für neue Entwicklungssessions auf anderen Rechnern.

---

## Projekt-Kurzübersicht

AstroRAW-o-Matic konvertiert DSLR-RAW-Dateien (Canon CR2) in FITS für die Astrofotografie –
mit **echten Metadaten im Header** (Teleskop, Filter, Objekt, Standort aus GUI oder Session-JSON,
Kamerawerte aus dem RAW). Rust + Tauri 2 + Svelte 5 // Autor: Kai Linde

Zwei gleichberechtigte Ziele:
1. **Konverter + GUI** – heute verfügbar (v0.4.x)
2. **N.I.N.A.-Plugin** – finales Ziel, Architektur + C#-Grundgerüst stehen

**GitHub:** https://github.com/lindekai/AstroRAW-o-Matic
**Community:** https://discord.gg/mvgC6aXY (Dark Matters) – in Credits und README immer prominent nennen

---

## Release-Stand

| Version | Status | Inhalt |
|---|---|---|
| v0.4.0 | ✅ **veröffentlicht** (Latest) | Release-Workflow repariert, FITS-ASCII-Fix, FOCALLEN-Warnung, README neu |
| v0.4.1 | 🟡 **Draft** – alle 13 Dateien vorhanden, Homebrew aktualisiert | Hell/Dunkel-Modus in der GUI |

**Nächster Schritt:** v0.4.1 prüfen und veröffentlichen
(https://github.com/lindekai/AstroRAW-o-Matic/releases → „Publish release“ oder
`gh release edit v0.4.1 --draft=false --latest`).

## Offene Punkte (Entscheidungen des Maintainers)

1. **PR #6 mergen** – Homebrew-Job wartet nur noch auf die CLI-Builds, nicht auf die GUI
   (bei v0.4.1 hat ein fehlender macOS-Runner das Formula-Update dreimal blockiert).
2. **Lizenz `rawler`** – ist **LGPL-2.1** und wird statisch gelinkt, das Projekt ist MIT.
   Optionen in `docs/LICENSE_NOTES.md`. Vor breiterer Verteilung klären.
3. **GUI-Build in der CI** (`ci.yml` schließt `astroraw-gui` aus) – ein Build-Job pro PR
   hätte den Tauri-Versionskonflikt vor dem Release gefunden.
4. **Node-20-Actions** – GitHub warnt, dass `actions/checkout@v4` u. a. auf Node 24 gezwungen werden.
5. **N.I.N.A.-Plugin** – `IPlugin`-Implementierung, braucht Windows + N.I.N.A. (siehe unten).

Alte, bereits gemergte Branches (`fix/ci-green`, `release/v0.4.0`, `release/v0.4.1`,
`feat/light-dark-theme`, `fix/release-cli-permissions`) können gelöscht werden.

---

## Release-Prozess (so funktioniert es jetzt)

```bash
# 1. Version an drei Stellen erhöhen
#    Cargo.toml ([workspace.package] version)
#    crates/astroraw-gui/src-tauri/tauri.conf.json ("version")
#    crates/astroraw-gui/frontend/package.json ("version")
cargo metadata --format-version 1 >/dev/null                      # Cargo.lock nachziehen
(cd crates/astroraw-gui/frontend && npm install --package-lock-only)

# 2. CHANGELOG: [Unreleased] → [x.y.z] // YYYY-MM-DD  (Release Notes werden daraus erzeugt!)

# 3. PR → CI grün → mergen → auf main taggen
git switch main && git pull
git tag -a vX.Y.Z -m "AstroRAW-o-Matic vX.Y.Z" && git push origin vX.Y.Z
```

`release.yml` macht dann:
1. `create-release` – **eine** Draft-Release, Text aus dem CHANGELOG-Abschnitt der Version
2. `cli` – 4 Plattformen, Upload per `gh release upload`
3. `gui` – Tauri-Installer für macOS arm64/x86_64, Windows, Linux (`tauri-action` mit `releaseId`)
4. `homebrew` – rechnet SHA256 des Quellarchivs, aktualisiert `Formula/astroraw-o-matic.rb`
   und pusht direkt auf `main`
5. Die Release bleibt **Draft** – manuell veröffentlichen.

### Stolperfallen, die schon passiert sind

| Symptom | Ursache / Lösung |
|---|---|
| `tauri build` bricht ab: „version mismatched Tauri packages“ | npm-Pakete auf dieselbe Minor-Version wie die Rust-Crates bringen (`~2.13.0` usw.). `Cargo.lock` ist deshalb versioniert. |
| CLI-Upload: `release not found` | Draft-Releases sind ohne `permissions: contents: write` unsichtbar (behoben). |
| Job „cancelled“, „not acquired by Runner … after multiple attempts“ | GitHub hat keinen macOS-Runner frei. `gh run rerun <run-id> --failed` – ggf. mehrfach. |
| Re-Run übernimmt Workflow-Fix nicht | Re-Runs nutzen die `release.yml` des getaggten Commits. Workflow-Fixes brauchen einen neuen Tag (bei einer unveröffentlichten Draft: Draft + Tag löschen, neu taggen). |
| Homebrew `--locked` scheitert | `Cargo.lock` muss im Repo und aktuell sein. |
| `macos-13`-Runner | abgeschaltet – Intel-Builds laufen als Cross-Build auf `macos-latest`. |

---

## Kritische technische Entscheidungen

### 1. Bayer-Pattern: GBRG (nicht RGGB!)

Canon 600D liefert nach dem rawler-Crop bei (152,56) das Muster **GBRG**.
Berechnung in `crates/astroraw-core/src/raw/reader.rs` via `shift_bayer_pattern()`.
Achtung: `inspect` zeigt für die 600D `RGGB` an, im FITS-Header steht korrekt `GBRG` – maßgeblich
ist der Header. (Die Anzeige in `inspect` sollte bei Gelegenheit angeglichen werden.)
Siril bestätigt beim Debayern: *„Filter Pattern: GBRG from header“*.

**Nicht ändern ohne neuen Siril-PCC-Test.**

### 2. Kein BZERO=32768, kein ROWORDER

Canon 14-bit (0..16383) passt in signed 16-bit. `ROWORDER` verursacht Bild-Flip in Siril.

### 3. PEDESTAL = Schwarzwert (z. B. 2046)

Siril zieht ihn vor dem Debayering ab.

### 4. FITS-Header nur ASCII

`to_fits_ascii()` in `crates/astroraw-core/src/fits/writer.rs`: ö → oe, µ → u, ° → deg …,
Apostrophe werden verdoppelt. Neue Header-Kommentare trotzdem ASCII schreiben (`[um]`, nicht `[µm]`).

### 5. FOCALLEN-Warnung

Stammt die Brennweite nur aus dem EXIF (Canon am Teleskop meldet z. B. 50 mm), wird sie
geschrieben, aber gewarnt. Die CLI zeigt Warnungen immer (`[WARN]`), die GUI als ⚠.

### 6. GUI-Farben nur über Theme-Variablen

Alle Farben in `crates/astroraw-gui/frontend/src/theme.css` (`--c-*`, dunkle + helle Palette).
Keine festen Hex-Farben in Komponenten. Details: `docs/ARCHITECTURE.md`.

### 7. Version in der GUI nie hart kodieren

Footer und About lesen sie per `getVersion()` aus `tauri.conf.json`.

### Photometrische Verifikation (Siril PCC, Gaia DR3)

Horsehead Nebula // Canon EOS 600D // 120s // ISO 800:

```
         CR2      FITS     Diff
K0 (R):  0.730    0.738    +1.1% ✅
K1 (G):  0.584    0.589    +0.9% ✅
K2 (B):  1.000    1.000     0.0% ✅
```

---

## Workspace-Struktur

```
AstroRAW-o-Matic/
├── Cargo.toml / Cargo.lock       # Workspace (v0.4.1), Lockfile ist versioniert
├── crates/
│   ├── astroraw-models/          # SessionMetadata, FitsHeader, RawMetadata
│   ├── astroraw-core/            # rawler, EXIF, Resolver, FITS-Writer (+ Tests)
│   ├── astroraw-cli/             # CLI-Binary astroraw-o-matic
│   └── astroraw-gui/
│       ├── frontend/             # Svelte 5 (theme.css, lib/theme.js, Komponenten)
│       └── src-tauri/            # Tauri 2 Backend, capabilities/default.json
├── integrations/nina-plugin/     # C#-Bridge-Plugin (Grundgerüst)
├── Formula/astroraw-o-matic.rb   # Homebrew (wird vom Release-Workflow aktualisiert)
├── .github/workflows/            # ci.yml (Tests 3 OS, ohne GUI), release.yml
├── docs/
│   ├── images/                   # README-Grafiken (Hero, GUI hell/dunkel, M 42, Dark-Matters-Logo)
│   ├── USER_GUIDE(.de).md, ARCHITECTURE.md, ROADMAP.md, LICENSE_NOTES.md
├── examples/                     # session.json, session_minimal.json,
│                                 # session_skywatcher_200pds.json (Kais echtes Setup)
├── tools/                        # README-Grafik-Generator, Siril-Skript (siehe tools/README.md)
└── logo/                         # Dark Matters Logo
```

---

## Entwicklungssetup (macOS)

```bash
# Rust (bei Homebrew-rustup ggf.: export PATH=/opt/homebrew/opt/rustup/bin:$PATH)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
node --version   # Node 20+

git clone https://github.com/lindekai/AstroRAW-o-Matic.git
cd AstroRAW-o-Matic

# CLI
cargo build --release --bin astroraw-o-matic
cargo test --workspace --exclude astroraw-gui
cargo fmt --check && cargo clippy --workspace --exclude astroraw-gui -- -D warnings   # wie CI

# GUI (Tauri-CLI muss nicht installiert sein – npx reicht)
cd crates/astroraw-gui
npm ci --prefix frontend
npx @tauri-apps/cli@2 dev                    # Entwicklung
npx @tauri-apps/cli@2 build --bundles app    # .app wie im Release
```

Ein Release-Build der GUI braucht mehrere GB in `target/` – auf genug freien Speicher achten.

---

## Testdaten (lokal, nicht im Repo)

`test-data/` steht in `.gitignore`. Auf dem Hauptrechner liegen dort echte N.I.N.A.-Subs
(Canon EOS 600D, 120 s, ISO 800, Skywatcher 200/1000 PDS + Baader MPCC III, UV/IR-Cut):

```
test-data/canon/
├── M 42_SW PDS_LIGHT_120.00_800_5.31_0034.cr2   (+ _0037, _0039)
└── Horsehead Nebula_SW PDS_LIGHT_120.00_800_4.59_0027.cr2   (+ _0018, _0023)
```

Auf einem neuen Rechner: ein paar CR2-Subs nach `test-data/canon/` kopieren, dann

```bash
target/release/astroraw-o-matic convert test-data/canon --output test-data/work/fits \
  --metadata examples/session_skywatcher_200pds.json --overwrite
```

Erwartung: keine Warnung, Header u. a. `BAYERPAT = 'GBRG'`, `FOCALLEN = 1000`, `FOCRATIO = 5`.
Siril-Rendering und Screenshots: `tools/README.md`.

---

## N.I.N.A.-Plugin (Windows-Rechner nötig)

Grundgerüst unter `integrations/nina-plugin/src/`. Offen:
- echte N.I.N.A.-`IPlugin`-Implementierung in `Plugin.cs`
- WPF-Einstellungs-UI (`PluginOptionsView.xaml`) vervollständigen
- Test mit echter N.I.N.A.-Installation + DSLR, Veröffentlichung im Plugin-Manager

Setup: `integrations/nina-plugin/docs/NINA_INTEGRATION.md`

---

*AstroRAW-o-Matic // Mostly harmless RAW conversion*
