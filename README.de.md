<p align="center"><a href="README.md">🇬🇧 English</a> · <b>🇩🇪 Deutsch</b></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/images/hero-light.svg">
    <img alt="AstroRAW-o-Matic – Canon-CR2-Bayer-Daten als FITS mit 62 N.I.N.A.-kompatiblen Header-Keywords" src="docs/images/hero-light.svg" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/lindekai/AstroRAW-o-Matic/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/lindekai/AstroRAW-o-Matic/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <a href="https://github.com/lindekai/AstroRAW-o-Matic/releases"><img alt="Release" src="https://img.shields.io/github/v/release/lindekai/AstroRAW-o-Matic?include_prereleases&style=flat-square&color=FFB547"></a>
  <img alt="Rust 1.87+" src="https://img.shields.io/badge/Rust-1.87%2B-B7410E?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2 + Svelte 5" src="https://img.shields.io/badge/GUI-Tauri%202%20%2B%20Svelte%205-24C8DB?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Plattformen" src="https://img.shields.io/badge/Plattform-macOS%20%7C%20Windows%20%7C%20Linux-5B6672?style=flat-square">
  <img alt="N.I.N.A.-kompatibler FITS-Header" src="https://img.shields.io/badge/FITS-N.I.N.A.--kompatibel-0B1020?style=flat-square">
  <a href="https://discord.gg/mvgC6aXY"><img alt="Dark Matters Discord" src="https://img.shields.io/badge/Discord-Dark%20Matters-5865F2?style=flat-square&logo=discord&logoColor=white"></a>
  <a href="LICENSE"><img alt="Lizenz MIT" src="https://img.shields.io/badge/Lizenz-MIT-5B6672?style=flat-square"></a>
</p>

<p align="center">
  <a href="#-highlights"><b>Highlights</b></a> ·
  <a href="#%EF%B8%8F-die-gui"><b>GUI</b></a> ·
  <a href="#-vorher--nachher-in-siril"><b>Siril</b></a> ·
  <a href="#-installation"><b>Installation</b></a> ·
  <a href="#%EF%B8%8F-cli"><b>CLI</b></a> ·
  <a href="docs/USER_GUIDE.de.md"><b>Handbuch</b></a> ·
  <a href="#%EF%B8%8F-roadmap"><b>Roadmap</b></a> ·
  <a href="CONTRIBUTING.md"><b>Mitmachen</b></a>
</p>

<p align="center">
  <b>Deine DSLR-RAWs als saubere, reproduzierbare FITS – bevor das Stacking überhaupt anfängt.</b><br>
  AstroRAW-o-Matic schreibt die unveränderten Bayer-Daten deiner Canon-CR2-Dateien in FITS,<br>
  mit einem vollständigen Astro-Header, den <a href="https://siril.org">Siril</a>, PixInsight und <a href="https://nighttime-imaging.eu/">N.I.N.A.</a>-Tools sofort verstehen.
</p>

> *„Der Weltraum ist groß. Wirklich groß. Du wirst einfach nicht glauben, wie gewaltig, ungeheuer, umwerfend groß er ist. Und CR2-Dateien, wie sich herausstellt, auch."*

---

## ✨ Highlights

| | |
|---|---|
| 🧩 **Echtes RAW, kein Debayering** | Das 14-Bit-Bayer-Mosaik landet 1:1 im FITS (BITPIX 16). Debayert wird dort, wo es hingehört: in deiner Stacking-Software. |
| 🎯 **Korrektes Bayer-Pattern** | Das Pattern wird für den *beschnittenen* Sensorbereich berechnet – eine Canon 600D liefert `GBRG`, nicht `RGGB`. Die photometrische Farbkalibrierung in Siril stimmt mit dem direkten CR2-Import überein (< 3 % Abweichung). |
| 🏷️ **62 N.I.N.A.-kompatible Keywords** | `BAYERPAT`, `PEDESTAL`, `EXPTIME`, `ISOSPEED`, `FOCRATIO`, Standort, Teleskop, Filter … genau das, was die Bearbeitungstools erwarten. |
| 🔁 **Reproduzierbar** | Ein Session-JSON beschreibt Ausrüstung und Nacht. Dieselbe Konvertierung Monate später – und dieselben FITS kommen heraus. |
| 🖥️ **GUI und CLI** | Drag & Drop in der Tauri-GUI oder skriptbar auf der Kommandozeile. Beide nutzen dieselbe Engine. |
| 🧪 **Dry-Run & Overrides** | Sehen, was passieren würde, bevor etwas geschrieben wird. Einzelne Dateien im Session-JSON als Dark/Flat/Bias markieren. |
| 🦀 **Reines Rust** | Keine C-Abhängigkeiten, ein Binary pro Plattform. macOS (Apple Silicon & Intel), Windows, Linux. |

## 🖥️ Die GUI

<p align="center">
  <img src="docs/images/gui-main.png" alt="AstroRAW-o-Matic-GUI: links das Session-Formular (Session, Kamera, Teleskop, Standort, Ausgabe), rechts die RAW-Dateiliste und der Konvertieren-Button" width="85%">
  <br><sub>Links das Session-Formular, rechts die RAW-Dateien – v0.4.0 unter macOS</sub>
</p>

- 📂 **Drag & Drop** von Dateien und ganzen Ordnern direkt aus Finder / Explorer – CR2s werden rekursiv gefunden
- 📝 **Session-Formular** mit Datum/Uhrzeit aus EXIF vorbelegt, Filterliste (UV/IR, DNB, Hα, OIII, SII, LRGB)
- 💾 **Session-JSON laden / speichern** über die Toolbar – dieselbe Datei, die auch die CLI liest
- ▶️ **Nach FITS konvertieren** mit Ergebnis pro Datei (✓ / ✗)

## 🔬 Vorher / Nachher in Siril

<table>
  <tr>
    <td align="center" width="50%"><img src="docs/images/siril-before.png" alt="Siril: RAW-Frame ohne korrektes Bayer-Pattern geöffnet – falsche Farben"></td>
    <td align="center" width="50%"><img src="docs/images/siril-after.png" alt="Siril: FITS aus AstroRAW-o-Matic, mit korrektem GBRG-Pattern debayert"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Vorher</b> – falsches Bayer-Pattern, Schwarzwert nicht abgezogen</sub></td>
    <td align="center"><sub><b>Nachher</b> – <code>BAYERPAT = 'GBRG'</code> und <code>PEDESTAL</code> aus dem Header, Siril debayert korrekt</sub></td>
  </tr>
</table>

Siril liest `BAYERPAT` und `PEDESTAL` direkt aus dem Header – keine manuelle Pattern-Auswahl, kein Farbstich nach dem Debayering.

## 🚀 Installation

### Download

Fertige Installer und CLI-Binaries zu jedem [Release](https://github.com/lindekai/AstroRAW-o-Matic/releases):

| Plattform | GUI | CLI |
|---|---|---|
| macOS Apple Silicon | `.dmg` (aarch64) | `astroraw-o-matic_*_macOS_arm64.tar.gz` |
| macOS Intel | `.dmg` (x64) | `astroraw-o-matic_*_macOS_x86_64.tar.gz` |
| Windows 10/11 | `.msi` / `-setup.exe` | `astroraw-o-matic_*_Windows_x86_64.zip` |
| Linux x86_64 | `.AppImage` / `.deb` / `.rpm` | `astroraw-o-matic_*_Linux_x86_64.tar.gz` |

> [!NOTE]
> Die macOS-Builds sind noch nicht notarisiert. Beim ersten Start: Rechtsklick auf die App → **Öffnen**.

### macOS (Homebrew, CLI)

```bash
brew tap lindekai/astroraw-o-matic https://github.com/lindekai/AstroRAW-o-Matic
brew install astroraw-o-matic
```

### Aus dem Quellcode

```bash
git clone https://github.com/lindekai/AstroRAW-o-Matic.git
cd AstroRAW-o-Matic
cargo build --release            # CLI → target/release/astroraw-o-matic

cd crates/astroraw-gui           # GUI (Node 20+)
npm install --prefix frontend
cargo tauri dev
```

Voraussetzung: Rust 1.87+ ([rustup](https://rustup.rs)). Keine C-Abhängigkeiten.

## ⌨️ CLI

```bash
astroraw-o-matic inspect IMG_0042.CR2                                  # EXIF- & RAW-Infos anzeigen
astroraw-o-matic convert ./RAW --output ./FITS --metadata session.json # eine ganze Nacht konvertieren
astroraw-o-matic convert IMG_0042.CR2 --output ./FITS --object M31 --type light
astroraw-o-matic convert ./RAW --output ./FITS --metadata session.json --dry-run
astroraw-o-matic validate session.json                                 # Session-JSON prüfen
```

Tipp: `alias arom='astroraw-o-matic'`. Alle Optionen: `astroraw-o-matic convert --help` und das [Handbuch](docs/USER_GUIDE.de.md).

<details>
<summary><b>Session-JSON</b> – der Vertrag zwischen dir, der CLI und dem FITS-Header</summary>

```json
{
  "schema_version": "1.0",
  "object": "M31 Andromeda Galaxy",
  "observer": "K. Linde",
  "session_date": "2024-09-15",
  "frame_type": "light",
  "equipment": {
    "telescope": "Skywatcher 80ED",
    "focal_length": 600,
    "aperture": 7.5,
    "filter": "L",
    "camera": { "make": "Canon", "model": "EOS 600Da", "pixel_size_x": 4.3, "pixel_size_y": 4.3 }
  },
  "location": { "latitude": 52.52, "longitude": 13.405, "elevation": 34.0, "site_name": "Backyard Observatory, Berlin" },
  "output": { "raw_mode": "raw_bayer", "header_mode": "astro", "overwrite": false, "write_history": true },
  "file_overrides": { "IMG_0001.CR2": { "frame_type": "dark" } }
}
```

**Priorität** (höchste zuerst): Datei-Override → Session-JSON → EXIF aus dem RAW → eingebaute Defaults.
Weitere Beispiele in [`examples/`](examples/).

</details>

<details>
<summary><b>FITS-Header</b> – die wichtigsten Keywords</summary>

| Keyword | Quelle | Bedeutung |
|---|---|---|
| `BAYERPAT` / `CFATYPE` | berechnet | Bayer-Pattern nach Sensor-Crop |
| `PEDESTAL` / `BLACKLVL` | RAW | Schwarzwert, Siril zieht ihn vor dem Debayering ab |
| `WHITELEV` / `BITDEPTH` | RAW | Sättigung und ADC-Bittiefe |
| `EXPTIME` / `ISOSPEED` / `DATE-OBS` | EXIF | Belichtung, ISO, Aufnahmezeit |
| `INSTRUME` / `XPIXSZ` / `YPIXSZ` | EXIF / JSON | Kamera und Pixelgröße |
| `TELESCOP` / `FOCALLEN` / `FOCRATIO` / `APTDIA` | EXIF / JSON | Optik |
| `OBJECT` / `IMAGETYP` / `FILTER` | JSON / CLI | Ziel, Frame-Typ, Filter |
| `SITELAT` / `SITELONG` / `SITEELEV` / `OBSERVER` | JSON | Standort und Beobachter |
| `SWCREATE` / `HISTORY` | automatisch | Herkunft |

Weitere Keywords und ihre Quellen: [Handbuch](docs/USER_GUIDE.de.md).

</details>

## 🧩 So funktioniert's

```mermaid
flowchart LR
    RAW["📷 CR2<br/>14-Bit-Bayer"] --> CORE
    JSON["📝 session.json"] --> CORE
    subgraph CORE["astroraw-core"]
      direction TB
      R["rawler: dekodieren + croppen"] --> M["Metadaten-Resolver<br/>Override → JSON → EXIF"]
      M --> F["FITS-Writer<br/>62 Keywords"]
    end
    CLI["⌨️ CLI"] -.-> CORE
    GUI["🖥️ Tauri-GUI"] -.-> CORE
    CORE --> FITS["🔭 FITS 16 Bit"] --> S["Siril · PixInsight · DSS"]
```

```
crates/
├── astroraw-models/   gemeinsame Datenmodelle (Session-JSON, FITS-Header, Frame-Typen)
├── astroraw-core/     Engine: RAW lesen, Metadaten auflösen, FITS schreiben
├── astroraw-cli/      CLI – dünne Schicht über dem Core
└── astroraw-gui/      Tauri 2 + Svelte 5 – derselbe Core, anderes Frontend
integrations/
└── nina-plugin/       N.I.N.A.-Bridge-Plugin-Scaffold (C#)
```

### 🔭 N.I.N.A.-Integration

Ein **Bridge-Plugin** für [N.I.N.A.](https://nighttime-imaging.eu/) ist in Arbeit: Es sammelt die Session-Metadaten
aus N.I.N.A., schreibt ein `session.json` und ruft für jedes neue Frame die CLI auf. Das Plugin enthält **keine
Konvertierungslogik** – die bleibt im Rust-Core. Details in [`integrations/nina-plugin/`](integrations/nina-plugin/).

## 📷 Unterstützte Formate

| Format | Status | Hinweis |
|---|---|---|
| Canon CR2 | ✅ | Canon 600D/60Da und ähnliche DSLRs |
| Canon CR3 | 🔜 | geplant |
| Nikon NEF | 🔜 | geplant |
| Sony ARW | 🔜 | geplant |

Ausgabe: FITS 16 Bit (BITPIX 16), RAW-Bayer-Mosaik.

## 🗺️ Roadmap

| # | Feature | Status |
|---|---|---|
| 1 | CR2 → FITS mit echten 14-Bit-Bayer-Daten | ✅ |
| 2 | Korrektes Bayer-Pattern nach Crop, photometrisch verifiziert | ✅ |
| 3 | 62 N.I.N.A.-kompatible FITS-Keywords | ✅ |
| 4 | CLI: `convert`, `inspect`, `validate`, Dry-Run, Overrides | ✅ |
| 5 | Tauri-GUI mit Drag & Drop für Dateien und Ordner | ✅ |
| 6 | Cross-Platform-Releases (GUI + CLI) und Homebrew | ✅ |
| 7 | N.I.N.A.-Bridge-Plugin (vollständige `IPlugin`-Implementierung) | 🚧 |
| 8 | Canon CR3, Nikon NEF, Sony ARW | 🔜 |
| 9 | Shell-Completions (bash, zsh, fish) | 🔜 |

Versionshistorie: [CHANGELOG.md](CHANGELOG.md).

## 🤔 Warum „AstroRAW-o-Matic"?

Weil jedes gute Werkzeug einen Namen braucht, der nach einem Küchengerät aus den 1950ern klingt. Und weil
*Per Anhalter durch die Galaxis* den Job schon zusammengefasst hat: **weitgehend harmlos**. Es nimmt deine RAWs,
macht genau eine Sache damit – aber richtig – und übergibt sie an die großen Werkzeuge.
Keine Konkurrenz zu PixInsight, Siril oder DeepSkyStacker, sondern der Schritt *davor*.

> *„Die Antwort ist 42. Die Frage ist, welches FITS-Keyword man dafür nimmt. Wir empfehlen OBJECT."*

## 🙏 Credits

- **Autor:** Kai Linde – [github.com/lindekai](https://github.com/lindekai)
- **Community:** [Dark Matters Discord](https://discord.gg/mvgC6aXY) – Fragen, Feedback, First-Light-Fotos
- **Bibliotheken:** [rawler](https://github.com/dnglab/dnglab) (RAW-Dekodierung), [kamadak-exif](https://github.com/kamadak/exif-rs), [clap](https://github.com/clap-rs/clap), [Tauri](https://tauri.app), [Svelte](https://svelte.dev) – siehe [Lizenzhinweise](docs/LICENSE_NOTES.md)

## 📄 Lizenz

[MIT](LICENSE) © 2026 Kai Linde.

---

<p align="center"><sub>N.I.N.A., Siril, PixInsight und DeepSkyStacker sind unabhängige Projekte. Dieses Projekt steht in keiner offiziellen Verbindung zu ihnen oder zu Canon.</sub></p>
