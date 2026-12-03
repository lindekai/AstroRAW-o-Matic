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
  <a href="#-zwei-ziele"><b>Ziele</b></a> ·
  <a href="#-der-konverter"><b>Konverter</b></a> ·
  <a href="#%EF%B8%8F-die-gui"><b>GUI</b></a> ·
  <a href="#-das-nina-plugin"><b>N.I.N.A.-Plugin</b></a> ·
  <a href="#-installation"><b>Installation</b></a> ·
  <a href="#%EF%B8%8F-cli"><b>CLI</b></a> ·
  <a href="#%EF%B8%8F-roadmap"><b>Roadmap</b></a> ·
  <a href="CONTRIBUTING.md"><b>Mitmachen</b></a>
</p>

<p align="center">
  <b>RAW zu FITS – und die FITS wissen tatsächlich, was sie sind.</b><br>
  AstroRAW-o-Matic macht aus Canon-DSLR-RAWs FITS-Dateien, in deren Header echte Daten stehen:<br>
  Kamerawerte aus dem RAW, dazu Teleskop, Filter, Objekt und Standort, die du in der GUI einträgst.
</p>

> *„Der Weltraum ist groß. Wirklich groß. Du wirst einfach nicht glauben, wie gewaltig, ungeheuer, umwerfend groß er ist. Und CR2-Dateien, wie sich herausstellt, auch."*

---

## 🎯 Zwei Ziele

<table>
<tr>
<td width="50%" valign="top">

### 🧾 Der Konverter – heute verfügbar

RAW rein, FITS raus – **mit vollständigem, korrektem Header**. Teleskop, Brennweite, Filter,
Objekt, Beobachter und Standort kommen aus einem Session-Formular in der GUI (oder einer
JSON-Datei); Belichtung, ISO, Bayer-Pattern und Schwarzwert direkt aus dem RAW.

Und nebenbei: eine ganze Nacht RAWs in einem Rutsch konvertiert.

</td>
<td width="50%" valign="top">

### 🔭 Das N.I.N.A.-Plugin – das finale Ziel

Eine DSLR in [N.I.N.A.](https://nighttime-imaging.eu/) speichert CR2s – das Plugin macht aus
jedem neuen Frame **noch während der Session** ein FITS, mit den Metadaten, die N.I.N.A.
ohnehin kennt: Zielkoordinaten, Filterrad, Fokussierer, Temperaturen, Guiding.

Stand: Architektur und C#-Grundgerüst stehen – [Details unten](#-das-nina-plugin).

</td>
</tr>
</table>

## 🧾 Der Konverter

| | |
|---|---|
| 🏷️ **Header mit echten Daten** | Bis zu 62 N.I.N.A.-kompatible Keywords – `OBJECT`, `TELESCOP`, `FOCALLEN`, `FILTER`, `SITELAT` … statt eines leeren FITS, das nur seine Pixelgröße kennt. |
| 🧩 **Echtes RAW, kein Debayering** | Das 14-Bit-Bayer-Mosaik landet 1:1 im FITS (BITPIX 16). Debayert wird in deiner Stacking-Software. |
| 🎯 **Korrektes Bayer-Pattern** | Berechnet für den *beschnittenen* Sensorbereich – eine Canon 600D liefert `GBRG`, nicht `RGGB`. Dazu `PEDESTAL`, damit Siril den Schwarzwert abzieht. |
| 🔁 **Reproduzierbar** | Die Session ist eine JSON-Datei. Gleiche Eingabe Monate später → gleiche FITS. |
| ⚡ **Schnelle Stapelkonvertierung** | Ein ganzer Ordner auf einmal, rekursiv, mit Dry-Run und Overrides pro Datei (Dark/Flat/Bias). |
| 🦀 **Reines Rust** | Keine C-Abhängigkeiten, ein Binary pro Plattform: macOS (Apple Silicon & Intel), Windows, Linux. |

### Das Ergebnis in Siril

<p align="center">
  <img src="docs/images/m42-siril.jpg" alt="M 42, Orionnebel: einzelnes 120-Sekunden-Sub einer Canon EOS 600D, mit AstroRAW-o-Matic konvertiert und in Siril mit dem Bayer-Pattern aus dem FITS-Header debayert" width="85%">
  <br><sub>M 42 – ein <b>einzelnes</b> 120-s-Sub, Canon EOS 600D, ISO 800 · Skywatcher 200/1000 PDS, Baader MPCC Mark III, UV/IR-Cut · aufgenommen mit N.I.N.A.<br>
  Mit AstroRAW-o-Matic konvertiert, in Siril 1.4 mit dem Pattern aus dem Header debayert (<i>„Filter Pattern: GBRG from header"</i>), nur Autostretch. Kein Stacking, keine Kalibrierung.</sub>
</p>

## 🖥️ Die GUI

<table>
  <tr>
    <td align="center" width="50%"><img src="docs/images/gui-dark.png" alt="AstroRAW-o-Matic-GUI im dunklen Modus: links das Session-Formular, rechts die RAW-Dateiliste und der Konvertieren-Button"></td>
    <td align="center" width="50%"><img src="docs/images/gui-light.png" alt="AstroRAW-o-Matic-GUI im hellen Modus: links das Session-Formular, rechts die RAW-Dateiliste und der Konvertieren-Button"></td>
  </tr>
  <tr>
    <td align="center"><sub>🌙 Dunkel</sub></td>
    <td align="center"><sub>☀️ Hell</sub></td>
  </tr>
</table>

Alles, was du links einträgst, steht danach im Header jeder konvertierten Datei:

| GUI-Feld | FITS-Keyword |
|---|---|
| Objekt · Beobachter · Frame-Typ · Filter | `OBJECT` · `OBSERVER` · `IMAGETYP` · `FILTER` |
| Session-Datum / -Uhrzeit (aus EXIF vorbelegt) | `DATE-OBS` |
| Teleskop / Objektiv · Brennweite · Öffnung | `TELESCOP` · `FOCALLEN` · `APTDIA` → `FOCRATIO` berechnet |
| Pixelgröße X / Y | `XPIXSZ` · `YPIXSZ` |
| Standortname · Breite · Länge · Höhe | `SITENAME` · `SITELAT` · `SITELONG` · `SITEELEV` |
| *automatisch aus dem RAW* | `INSTRUME` `EXPTIME` `ISOSPEED` `BAYERPAT` `PEDESTAL` `WHITELEV` `BITDEPTH` … |

- 📂 **Drag & Drop** von Dateien und ganzen Ordnern – CR2s werden rekursiv gefunden
- 💾 **Session-JSON laden / speichern** – eine Datei pro Setup, auch für die CLI nutzbar
- ▶️ **Nach FITS konvertieren** mit Ergebnis pro Datei (✓ / ✗)
- 🌓 **Heller und dunkler Modus** – *Auto* folgt der Systemeinstellung, oder Hell / Dunkel fest in der Toolbar wählen *(ab dem nächsten Release nach v0.4.0)*

## 🔭 Das N.I.N.A.-Plugin

Das Plugin ist das finale Ziel: **konvertieren, während die Session läuft**, mit Metadaten,
die nur N.I.N.A. kennt.

```mermaid
flowchart LR
    N["🔭 N.I.N.A.-Sequenz<br/>Canon-DSLR"] -->|Bild gespeichert| P["AstroRAW-o-Matic<br/>Bridge-Plugin (C#)"]
    P -->|"session.json<br/>Ziel-RA/Dec, Filter,<br/>Fokus, Temperaturen, Guiding"| C["astroraw-o-matic CLI"]
    N -.->|CR2| C
    C --> F["📄 FITS<br/>vollständiger Header"]
```

Das Plugin enthält **keine Konvertierungslogik** – es sammelt die Metadaten und ruft dieselbe
Rust-Engine auf wie CLI und GUI. Jedes FITS ist also identisch, egal wie es entstanden ist.

| Baustein | Stand |
|---|---|
| Architektur & Datenfluss N.I.N.A. → Session-JSON → CLI | ✅ |
| `MetadataBuilder` – N.I.N.A.-Kontext → Session-JSON | ✅ Grundgerüst |
| `BridgeService` – ruft die CLI asynchron auf | ✅ Grundgerüst |
| Einstellungsansicht (WPF) | ✅ Entwurf |
| N.I.N.A.-`IPlugin`-Implementierung | 🚧 offen |
| Test in einer echten N.I.N.A.-Session, Release im Plugin-Manager | 🔜 |

Details und UI-Vorschau: [`integrations/nina-plugin/`](integrations/nina-plugin/).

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

<p align="center">
  <a href="https://discord.gg/mvgC6aXY">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark-matters-white.svg">
      <img alt="Dark-Matters-Logo" src="docs/images/dark-matters-black.svg" width="120">
    </picture>
  </a>
</p>

<p align="center">
  <b>Dark Matters – Astro Community</b><br>
  AstroRAW-o-Matic entsteht in und mit der Dark-Matters-Community – Ideen, Testdaten,<br>
  Feedback und First-Light-Fotos kommen von dort. Fragen und Diskussionen sind willkommen:<br>
  <a href="https://discord.gg/mvgC6aXY"><img alt="Dark Matters auf Discord beitreten" src="https://img.shields.io/badge/Discord-Dark%20Matters%20beitreten-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

- **Autor:** Kai Linde – [github.com/lindekai](https://github.com/lindekai)
- **Community:** [Dark Matters – Astro Community](https://discord.gg/mvgC6aXY)
- **Bibliotheken:** [rawler](https://github.com/dnglab/dnglab) (RAW-Dekodierung), [kamadak-exif](https://github.com/kamadak/exif-rs), [clap](https://github.com/clap-rs/clap), [Tauri](https://tauri.app), [Svelte](https://svelte.dev) – siehe [Lizenzhinweise](docs/LICENSE_NOTES.md)

## 📄 Lizenz

[MIT](LICENSE) © 2026 Kai Linde.

---

<p align="center"><sub>N.I.N.A., Siril, PixInsight und DeepSkyStacker sind unabhängige Projekte. Dieses Projekt steht in keiner offiziellen Verbindung zu ihnen oder zu Canon.</sub></p>
