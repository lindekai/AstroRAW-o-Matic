# tools/

Hilfsskripte für die README-Grafiken. Nichts davon wird für den Build gebraucht.

## `make_readme_svgs.py` – Hero-Banner

```bash
python3 tools/make_readme_svgs.py docs/images
```

Erzeugt `docs/images/hero-{light,dark}.svg` (Deutsch) und `hero-en-{light,dark}.svg` (Englisch).
Die FITS-Karte rechts zeigt blau die Keywords aus dem RAW, orange die aus der GUI.
Vorschau als PNG: `rsvg-convert -w 1280 docs/images/hero-dark.svg -o /tmp/hero.png`.

## `siril_render.ssf` – M 42 in Siril (`docs/images/m42-siril.jpg`)

1. RAW konvertieren (Testdaten liegen lokal in `test-data/canon/`, nicht im Repo):
   ```bash
   cargo build --release --bin astroraw-o-matic
   target/release/astroraw-o-matic convert "test-data/canon/M 42_SW PDS_LIGHT_120.00_800_5.31_0034.cr2" \
     --output test-data/work/fits --metadata examples/session_skywatcher_200pds.json --overwrite
   cp "test-data/work/fits/M 42_SW PDS_LIGHT_120.00_800_5.31_0034.fits" test-data/work/fits/m42.fits
   ```
2. Siril rendern lassen:
   ```bash
   /Applications/Siril.app/Contents/MacOS/siril-cli -d "$PWD/test-data/work/fits" -s "$PWD/tools/siril_render.ssf"
   ```
3. Verkleinern: `magick test-data/work/fits/m42_siril.png -resize 1600x -quality 85 -strip docs/images/m42-siril.jpg`

Achtung: Siril schreibt große Zwischendateien (`pp_m42.fit`, 32 Bit, 3 Kanäle, ~200 MB) –
`test-data/work/` danach aufräumen.

## GUI-Screenshots (`docs/images/gui-dark.png`, `gui-light.png`)

App bauen und starten, dann – weil *Auto* der Systemeinstellung folgt – die macOS-Darstellung
umschalten und das Fenster fotografieren (Fenster vorher auf 730,125 setzen, Größe 1100×1030):

```bash
cd crates/astroraw-gui && npx @tauri-apps/cli@2 build --bundles app && cd ../..
open target/release/bundle/macos/AstroRAW-o-Matic.app
osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to true'
screencapture -x -R 730,125,1100,1030 docs/images/gui-dark.png
osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to false'
screencapture -x -R 730,125,1100,1030 docs/images/gui-light.png
```

Danach die eigene Darstellungs-Einstellung wiederherstellen.
