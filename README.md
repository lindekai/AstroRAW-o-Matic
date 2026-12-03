<p align="center"><b>🇬🇧 English</b> · <a href="README.de.md">🇩🇪 Deutsch</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-en-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/images/hero-en-light.svg">
    <img alt="AstroRAW-o-Matic – Canon CR2 Bayer data to FITS with 62 N.I.N.A.-compatible header keywords" src="docs/images/hero-en-light.svg" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/lindekai/AstroRAW-o-Matic/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/lindekai/AstroRAW-o-Matic/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <a href="https://github.com/lindekai/AstroRAW-o-Matic/releases"><img alt="Release" src="https://img.shields.io/github/v/release/lindekai/AstroRAW-o-Matic?include_prereleases&style=flat-square&color=FFB547"></a>
  <img alt="Rust 1.87+" src="https://img.shields.io/badge/Rust-1.87%2B-B7410E?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2 + Svelte 5" src="https://img.shields.io/badge/GUI-Tauri%202%20%2B%20Svelte%205-24C8DB?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Platforms" src="https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-5B6672?style=flat-square">
  <img alt="N.I.N.A.-compatible FITS header" src="https://img.shields.io/badge/FITS-N.I.N.A.--compatible-0B1020?style=flat-square">
  <a href="https://discord.gg/mvgC6aXY"><img alt="Dark Matters Discord" src="https://img.shields.io/badge/Discord-Dark%20Matters-5865F2?style=flat-square&logo=discord&logoColor=white"></a>
  <a href="LICENSE"><img alt="License MIT" src="https://img.shields.io/badge/License-MIT-5B6672?style=flat-square"></a>
</p>

<p align="center">
  <a href="#-highlights"><b>Highlights</b></a> ·
  <a href="#%EF%B8%8F-the-gui"><b>GUI</b></a> ·
  <a href="#-before--after-in-siril"><b>Siril</b></a> ·
  <a href="#-installation"><b>Installation</b></a> ·
  <a href="#%EF%B8%8F-cli"><b>CLI</b></a> ·
  <a href="docs/USER_GUIDE.md"><b>User guide</b></a> ·
  <a href="#%EF%B8%8F-roadmap"><b>Roadmap</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a>
</p>

<p align="center">
  <b>Your DSLR RAWs as clean, reproducible FITS – before stacking even starts.</b><br>
  AstroRAW-o-Matic writes the untouched Bayer data of your Canon CR2 files into FITS,<br>
  with a complete astro header that <a href="https://siril.org">Siril</a>, PixInsight and <a href="https://nighttime-imaging.eu/">N.I.N.A.</a> tools understand right away.
</p>

> *"Space is big. You just won't believe how vastly, hugely, mind-bogglingly big it is. And it turns out, so are CR2 files."*

---

## ✨ Highlights

| | |
|---|---|
| 🧩 **True RAW, no debayer** | The 14-bit Bayer mosaic goes into FITS 1:1 (BITPIX 16). Debayering stays where it belongs: in your stacking software. |
| 🎯 **Correct Bayer pattern** | The pattern is computed for the *cropped* sensor area – a Canon 600D yields `GBRG`, not `RGGB`. Photometric colour calibration in Siril matches direct CR2 import (< 3 % deviation). |
| 🏷️ **62 N.I.N.A.-compatible keywords** | `BAYERPAT`, `PEDESTAL`, `EXPTIME`, `ISOSPEED`, `FOCRATIO`, site, telescope, filter … exactly what the processing tools expect. |
| 🔁 **Reproducible** | One session JSON describes equipment and night. Run the same conversion months later – and get the same FITS. |
| 🖥️ **GUI and CLI** | Drag & drop in the Tauri GUI, or scriptable on the command line. Both use the same engine. |
| 🧪 **Dry run & overrides** | See what would happen before anything is written. Mark individual files as dark/flat/bias in the session JSON. |
| 🦀 **Pure Rust** | No C dependencies, one binary per platform. macOS (Apple Silicon & Intel), Windows, Linux. |

## 🖥️ The GUI

<p align="center">
  <img src="docs/images/gui-main.png" alt="AstroRAW-o-Matic GUI: session form on the left (session, camera, telescope, location, output), RAW file list and convert button on the right" width="85%">
  <br><sub>Session form on the left, RAW files on the right – v0.4.0 on macOS</sub>
</p>

- 📂 **Drag & drop** files and whole folders straight from Finder / Explorer – CR2s are found recursively
- 📝 **Session form** with date/time pre-filled from EXIF, filter list (UV/IR, DNB, Hα, OIII, SII, LRGB)
- 💾 **Load / save session JSON** from the toolbar – the same file the CLI reads
- ▶️ **Convert to FITS** with a result per file (✓ / ✗)

## 🔬 Before / after in Siril

<table>
  <tr>
    <td align="center" width="50%"><img src="docs/images/siril-before.png" alt="Siril: RAW frame opened without correct Bayer pattern – wrong colours"></td>
    <td align="center" width="50%"><img src="docs/images/siril-after.png" alt="Siril: FITS from AstroRAW-o-Matic, debayered with the correct GBRG pattern"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Before</b> – wrong Bayer pattern, black level not subtracted</sub></td>
    <td align="center"><sub><b>After</b> – <code>BAYERPAT = 'GBRG'</code> and <code>PEDESTAL</code> from the header, Siril debayers correctly</sub></td>
  </tr>
</table>

Siril reads `BAYERPAT` and `PEDESTAL` straight from the header – no manual pattern selection, no colour cast after debayering.

## 🚀 Installation

### Download

Ready-made installers and CLI binaries for every [release](https://github.com/lindekai/AstroRAW-o-Matic/releases):

| Platform | GUI | CLI |
|---|---|---|
| macOS Apple Silicon | `.dmg` (aarch64) | `astroraw-o-matic_*_macOS_arm64.tar.gz` |
| macOS Intel | `.dmg` (x64) | `astroraw-o-matic_*_macOS_x86_64.tar.gz` |
| Windows 10/11 | `.msi` / `-setup.exe` | `astroraw-o-matic_*_Windows_x86_64.zip` |
| Linux x86_64 | `.AppImage` / `.deb` / `.rpm` | `astroraw-o-matic_*_Linux_x86_64.tar.gz` |

> [!NOTE]
> The macOS builds are not notarised yet. On first launch: right-click the app → **Open**.

### macOS (Homebrew, CLI)

```bash
brew tap lindekai/astroraw-o-matic https://github.com/lindekai/AstroRAW-o-Matic
brew install astroraw-o-matic
```

### From source

```bash
git clone https://github.com/lindekai/AstroRAW-o-Matic.git
cd AstroRAW-o-Matic
cargo build --release            # CLI → target/release/astroraw-o-matic

cd crates/astroraw-gui           # GUI (Node 20+)
npm install --prefix frontend
cargo tauri dev
```

Requires Rust 1.87+ ([rustup](https://rustup.rs)). No C dependencies.

## ⌨️ CLI

```bash
astroraw-o-matic inspect IMG_0042.CR2                                  # show EXIF & RAW info
astroraw-o-matic convert ./RAW --output ./FITS --metadata session.json # convert a whole night
astroraw-o-matic convert IMG_0042.CR2 --output ./FITS --object M31 --type light
astroraw-o-matic convert ./RAW --output ./FITS --metadata session.json --dry-run
astroraw-o-matic validate session.json                                 # check a session JSON
```

Tip: `alias arom='astroraw-o-matic'`. All options: `astroraw-o-matic convert --help` and the [user guide](docs/USER_GUIDE.md).

<details>
<summary><b>Session JSON</b> – the contract between you, the CLI and the FITS header</summary>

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

**Priority** (highest first): file override → session JSON → EXIF from the RAW → built-in defaults.
More examples in [`examples/`](examples/).

</details>

<details>
<summary><b>FITS header</b> – the most important keywords</summary>

| Keyword | Source | Meaning |
|---|---|---|
| `BAYERPAT` / `CFATYPE` | computed | Bayer pattern after sensor crop |
| `PEDESTAL` / `BLACKLVL` | RAW | black level, Siril subtracts it before debayering |
| `WHITELEV` / `BITDEPTH` | RAW | saturation and ADC bit depth |
| `EXPTIME` / `ISOSPEED` / `DATE-OBS` | EXIF | exposure, ISO, time of capture |
| `INSTRUME` / `XPIXSZ` / `YPIXSZ` | EXIF / JSON | camera and pixel size |
| `TELESCOP` / `FOCALLEN` / `FOCRATIO` / `APTDIA` | EXIF / JSON | optics |
| `OBJECT` / `IMAGETYP` / `FILTER` | JSON / CLI | target, frame type, filter |
| `SITELAT` / `SITELONG` / `SITEELEV` / `OBSERVER` | JSON | site and observer |
| `SWCREATE` / `HISTORY` | auto | provenance |

More keywords and their sources: [user guide](docs/USER_GUIDE.md).

</details>

## 🧩 How it works

```mermaid
flowchart LR
    RAW["📷 CR2<br/>14-bit Bayer"] --> CORE
    JSON["📝 session.json"] --> CORE
    subgraph CORE["astroraw-core"]
      direction TB
      R["rawler: decode + crop"] --> M["metadata resolver<br/>override → JSON → EXIF"]
      M --> F["FITS writer<br/>62 keywords"]
    end
    CLI["⌨️ CLI"] -.-> CORE
    GUI["🖥️ Tauri GUI"] -.-> CORE
    CORE --> FITS["🔭 FITS 16-bit"] --> S["Siril · PixInsight · DSS"]
```

```
crates/
├── astroraw-models/   shared data models (session JSON, FITS header, frame types)
├── astroraw-core/     engine: RAW reading, metadata resolution, FITS writing
├── astroraw-cli/      CLI – thin layer over the core
└── astroraw-gui/      Tauri 2 + Svelte 5 – same core, different frontend
integrations/
└── nina-plugin/       N.I.N.A. Bridge Plugin scaffold (C#)
```

### 🔭 N.I.N.A. integration

A **bridge plugin** for [N.I.N.A.](https://nighttime-imaging.eu/) is in development: it collects the session metadata
from N.I.N.A., writes a `session.json` and calls the CLI for every new frame. The plugin contains **no conversion
logic** – that stays in the Rust core. Details in [`integrations/nina-plugin/`](integrations/nina-plugin/).

## 📷 Supported formats

| Format | Status | Notes |
|---|---|---|
| Canon CR2 | ✅ | Canon 600D/60Da and similar DSLRs |
| Canon CR3 | 🔜 | planned |
| Nikon NEF | 🔜 | planned |
| Sony ARW | 🔜 | planned |

Output: FITS 16-bit (BITPIX 16), RAW Bayer mosaic.

## 🗺️ Roadmap

| # | Feature | Status |
|---|---|---|
| 1 | CR2 → FITS with real 14-bit Bayer data | ✅ |
| 2 | Correct Bayer pattern after crop, photometrically verified | ✅ |
| 3 | 62 N.I.N.A.-compatible FITS keywords | ✅ |
| 4 | CLI: `convert`, `inspect`, `validate`, dry run, overrides | ✅ |
| 5 | Tauri GUI with drag & drop for files and folders | ✅ |
| 6 | Cross-platform releases (GUI + CLI) and Homebrew | ✅ |
| 7 | N.I.N.A. bridge plugin (full `IPlugin` implementation) | 🚧 |
| 8 | Canon CR3, Nikon NEF, Sony ARW | 🔜 |
| 9 | Shell completions (bash, zsh, fish) | 🔜 |

Version history: [CHANGELOG.md](CHANGELOG.md).

## 🤔 Why "AstroRAW-o-Matic"?

Because every good tool needs a name that sounds like a 1950s kitchen appliance. And because the
*Hitchhiker's Guide to the Galaxy* already summed up the job: **mostly harmless**. It takes your RAWs,
does exactly one thing with them – properly – and hands them over to the big tools.
Not a competitor to PixInsight, Siril or DeepSkyStacker, but the step *before* them.

> *"The answer is 42. The question is what FITS keyword to use for it. We recommend OBJECT."*

## 🙏 Credits

- **Author:** Kai Linde – [github.com/lindekai](https://github.com/lindekai)
- **Community:** [Dark Matters Discord](https://discord.gg/mvgC6aXY) – questions, feedback, first light photos
- **Libraries:** [rawler](https://github.com/dnglab/dnglab) (RAW decoding), [kamadak-exif](https://github.com/kamadak/exif-rs), [clap](https://github.com/clap-rs/clap), [Tauri](https://tauri.app), [Svelte](https://svelte.dev) – see [license notes](docs/LICENSE_NOTES.md)

## 📄 License

[MIT](LICENSE) © 2026 Kai Linde.

---

<p align="center"><sub>N.I.N.A., Siril, PixInsight and DeepSkyStacker are independent projects. This project has no official affiliation with them or with Canon.</sub></p>
