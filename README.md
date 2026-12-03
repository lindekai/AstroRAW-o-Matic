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
  <a href="#-two-goals"><b>Goals</b></a> ·
  <a href="#-the-converter"><b>Converter</b></a> ·
  <a href="#%EF%B8%8F-the-gui"><b>GUI</b></a> ·
  <a href="#-the-nina-plugin"><b>N.I.N.A. plugin</b></a> ·
  <a href="#-installation"><b>Installation</b></a> ·
  <a href="#%EF%B8%8F-cli"><b>CLI</b></a> ·
  <a href="#%EF%B8%8F-roadmap"><b>Roadmap</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a>
</p>

<p align="center">
  <b>RAW to FITS – and the FITS actually know what they are.</b><br>
  AstroRAW-o-Matic turns Canon DSLR RAWs into FITS whose header carries real data:<br>
  camera values from the RAW, plus telescope, filter, target and site that you enter in the GUI.
</p>

> *"Space is big. You just won't believe how vastly, hugely, mind-bogglingly big it is. And it turns out, so are CR2 files."*

---

## 🎯 Two goals

<table>
<tr>
<td width="50%" valign="top">

### 🧾 The converter – available now

RAW in, FITS out – **with a complete, correct header**. Telescope, focal length, filter,
target, observer and site come from a session form in the GUI (or a JSON file); exposure,
ISO, Bayer pattern and black level come straight from the RAW.

And on the side: a whole night of RAWs converted in one go.

</td>
<td width="50%" valign="top">

### 🔭 The N.I.N.A. plugin – the final goal

A DSLR in [N.I.N.A.](https://nighttime-imaging.eu/) saves CR2s – the plugin turns every new
frame **during the session** into a FITS, with the metadata N.I.N.A. already knows:
target coordinates, filter wheel, focuser, temperatures, guiding.

Status: architecture and C# scaffold are in place – [details below](#-the-nina-plugin).

</td>
</tr>
</table>

## 🧾 The converter

| | |
|---|---|
| 🏷️ **Header with real data** | Up to 62 N.I.N.A.-compatible keywords – `OBJECT`, `TELESCOP`, `FOCALLEN`, `FILTER`, `SITELAT` … instead of an empty FITS that only knows its pixel size. |
| 🧩 **True RAW, no debayer** | The 14-bit Bayer mosaic goes into FITS 1:1 (BITPIX 16). Debayering stays in your stacking software. |
| 🎯 **Correct Bayer pattern** | Computed for the *cropped* sensor area – a Canon 600D yields `GBRG`, not `RGGB`. Plus `PEDESTAL`, so Siril subtracts the black level. |
| 🔁 **Reproducible** | The session is a JSON file. Same input months later → same FITS. |
| ⚡ **Fast batch conversion** | A whole folder at once, recursively, with dry run and per-file overrides (dark/flat/bias). |
| 🦀 **Pure Rust** | No C dependencies, one binary per platform: macOS (Apple Silicon & Intel), Windows, Linux. |

### The result in Siril

<p align="center">
  <img src="docs/images/m42-siril.jpg" alt="M 42, Orion Nebula: single 120-second sub from a Canon EOS 600D, converted by AstroRAW-o-Matic and debayered in Siril with the Bayer pattern from the FITS header" width="85%">
  <br><sub>M 42 – a <b>single</b> 120 s sub, Canon EOS 600D, ISO 800 · Skywatcher 200/1000 PDS, Baader MPCC Mark III, UV/IR cut · captured with N.I.N.A.<br>
  Converted by AstroRAW-o-Matic, debayered in Siril 1.4 with the pattern from the header (<i>"Filter Pattern: GBRG from header"</i>), autostretch only. No stacking, no calibration.</sub>
</p>

## 🖥️ The GUI

<table>
  <tr>
    <td align="center" width="50%"><img src="docs/images/gui-dark.png" alt="AstroRAW-o-Matic GUI in dark mode: session form on the left, RAW file list and convert button on the right"></td>
    <td align="center" width="50%"><img src="docs/images/gui-light.png" alt="AstroRAW-o-Matic GUI in light mode: session form on the left, RAW file list and convert button on the right"></td>
  </tr>
  <tr>
    <td align="center"><sub>🌙 Dark</sub></td>
    <td align="center"><sub>☀️ Light</sub></td>
  </tr>
</table>

Everything you enter on the left ends up in the header of every converted file:

| GUI field | FITS keyword |
|---|---|
| Object · Observer · Frame type · Filter | `OBJECT` · `OBSERVER` · `IMAGETYP` · `FILTER` |
| Session date / time (pre-filled from EXIF) | `DATE-OBS` |
| Telescope / lens · Focal length · Aperture | `TELESCOP` · `FOCALLEN` · `APTDIA` → `FOCRATIO` computed |
| Pixel size X / Y | `XPIXSZ` · `YPIXSZ` |
| Site name · Latitude · Longitude · Elevation | `SITENAME` · `SITELAT` · `SITELONG` · `SITEELEV` |
| *from the RAW automatically* | `INSTRUME` `EXPTIME` `ISOSPEED` `BAYERPAT` `PEDESTAL` `WHITELEV` `BITDEPTH` … |

- 📂 **Drag & drop** files and whole folders – CR2s are found recursively
- 💾 **Load / save session JSON** – one file per setup, reusable for the CLI
- ▶️ **Convert to FITS** with a result per file (✓ / ✗)
- 🌓 **Light and dark mode** – *Auto* follows your system setting, or pin light / dark in the toolbar *(from the next release after v0.4.0)*

## 🔭 The N.I.N.A. plugin

The plugin is the final goal: **convert while the session is running**, with metadata
that only N.I.N.A. knows.

```mermaid
flowchart LR
    N["🔭 N.I.N.A. sequence<br/>Canon DSLR"] -->|image saved| P["AstroRAW-o-Matic<br/>Bridge Plugin (C#)"]
    P -->|"session.json<br/>target RA/Dec, filter,<br/>focuser, temps, guiding"| C["astroraw-o-matic CLI"]
    N -.->|CR2| C
    C --> F["📄 FITS<br/>complete header"]
```

The plugin contains **no conversion logic** – it collects the metadata and calls the same Rust
engine as CLI and GUI. So every FITS is identical, no matter how it was created.

| Part | Status |
|---|---|
| Architecture & data flow N.I.N.A. → session JSON → CLI | ✅ |
| `MetadataBuilder` – N.I.N.A. context → session JSON | ✅ scaffold |
| `BridgeService` – calls the CLI asynchronously | ✅ scaffold |
| Settings view (WPF) | ✅ draft |
| N.I.N.A. `IPlugin` implementation | 🚧 open |
| Test in a real N.I.N.A. session, plugin manager release | 🔜 |

Details and UI preview: [`integrations/nina-plugin/`](integrations/nina-plugin/).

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

<p align="center">
  <a href="https://discord.gg/mvgC6aXY">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark-matters-white.svg">
      <img alt="Dark Matters logo" src="docs/images/dark-matters-black.svg" width="120">
    </picture>
  </a>
</p>

<p align="center">
  <b>Dark Matters – Astro Community</b><br>
  AstroRAW-o-Matic is developed in and with the Dark Matters community – ideas, test data,<br>
  feedback and first light photos come from there. Questions and discussion are welcome:<br>
  <a href="https://discord.gg/mvgC6aXY"><img alt="Join Dark Matters on Discord" src="https://img.shields.io/badge/Discord-Join%20Dark%20Matters-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

- **Author:** Kai Linde – [github.com/lindekai](https://github.com/lindekai)
- **Community:** [Dark Matters – Astro Community](https://discord.gg/mvgC6aXY)
- **Libraries:** [rawler](https://github.com/dnglab/dnglab) (RAW decoding), [kamadak-exif](https://github.com/kamadak/exif-rs), [clap](https://github.com/clap-rs/clap), [Tauri](https://tauri.app), [Svelte](https://svelte.dev) – see [license notes](docs/LICENSE_NOTES.md)

## 📄 License

[MIT](LICENSE) © 2026 Kai Linde.

---

<p align="center"><sub>N.I.N.A., Siril, PixInsight and DeepSkyStacker are independent projects. This project has no official affiliation with them or with Canon.</sub></p>
