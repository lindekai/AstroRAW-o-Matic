#!/usr/bin/env python3
"""Erzeugt die Hero-Banner (hell/dunkel, DE/EN) fuer das AstroRAW-o-Matic-README.

Aufruf: python3 tools/make_readme_svgs.py docs/images
Ausgabe: hero-{light,dark}.svg      (Deutsch)
         hero-en-{light,dark}.svg   (English)

Stil angelehnt an AstroOyInk / NINA_Pocket_Companion: Sternenhimmel, grosse
Wortmarke links, rechts das Motiv – hier die Pipeline CR2 -> FITS.
"""
import os
import random
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else "docs/images"
LANG = "de"

FONT = "ui-sans-serif, -apple-system, 'SF Pro Display', 'Segoe UI', Roboto, Helvetica, Arial, sans-serif"
MONO = "ui-monospace, 'SF Mono', Menlo, Consolas, monospace"

THEMES = {
    "dark": dict(bg="#0B1020", bg2="#141B33", star="#E9ECF5", title="#F1F3F8", sub="#9AA4C0",
                 accent="#FFB547", chip="#151C33", chipline="#2A3458", card="#111830",
                 cardline="#2A3458", code="#C9D1E8", key="#7FB3FF", val="#FFB547",
                 shadow="#000000"),
    "light": dict(bg="#F4F5F8", bg2="#E6E9F1", star="#9AA3BC", title="#111522", sub="#4E586F",
                  accent="#C46A00", chip="#FFFFFF", chipline="#D3D8E4", card="#FFFFFF",
                  cardline="#D3D8E4", code="#2B3245", key="#2457B3", val="#B35C00",
                  shadow="#7A8194"),
}
# Bayer-Farben (GBRG, wie Canon 600D nach Crop)
BR, BG, BB = "#E5484D", "#30A46C", "#3E63DD"


def tr(de, en):
    return en if LANG == "en" else de


def bayer(x, y, cell, n):
    """n x n Bayer-Mosaik im GBRG-Muster."""
    s = []
    for r in range(n):
        for c in range(n):
            if r % 2 == 0:
                col = BG if c % 2 == 0 else BB
            else:
                col = BR if c % 2 == 0 else BG
            op = 0.55 + 0.4 * random.Random(r * 31 + c).random()
            s.append(f'<rect x="{x + c * cell}" y="{y + r * cell}" width="{cell - 1}" height="{cell - 1}" '
                     f'fill="{col}" opacity="{op:.2f}"/>')
    return "".join(s)


def raw_card(t, x, y):
    w, h = 200, 266
    s = [f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="14" fill="{t["card"]}" stroke="{t["cardline"]}"/>',
         # Eselsohr
         f'<path d="M{x + w - 34} {y} L{x + w} {y + 34} L{x + w - 34} {y + 34} Z" fill="{t["cardline"]}"/>',
         f'<text x="{x + 20}" y="{y + 36}" font-family="{MONO}" font-size="15" font-weight="700" fill="{t["title"]}">M42_0034.CR2</text>',
         f'<text x="{x + 20}" y="{y + 58}" font-family="{FONT}" font-size="12" fill="{t["sub"]}">Canon EOS 600D · 14-bit</text>',
         bayer(x + 20, y + 74, 20, 8),
         f'<text x="{x + 20}" y="{y + 254}" font-family="{FONT}" font-size="12" fill="{t["sub"]}">{tr("RAW-Mosaik, GBRG", "RAW mosaic, GBRG")}</text>']
    return "".join(s)


def fits_card(t, x, y):
    """FITS-Header: blau = aus dem RAW, orange = in der GUI eingetragen."""
    w, h = 330, 300
    raw, gui = "raw", "gui"
    lines = [("INSTRUME", "'Canon EOS 600D'", raw), ("EXPTIME", "120.0", raw), ("ISOSPEED", "800", raw),
             ("DATE-OBS", "'2024-01-20T01:40'", raw), ("BAYERPAT", "'GBRG'", raw), ("PEDESTAL", "2046", raw),
             ("OBJECT", "'M 42'", gui), ("TELESCOP", "'Skywatcher 200/1000 PDS'", gui), ("FOCALLEN", "1000.0", gui),
             ("FOCRATIO", "5.0", gui), ("FILTER", "'UV/IR Cut'", gui), ("OBSERVER", "'Kai Linde'", gui)]
    s = [f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="14" fill="{t["card"]}" stroke="{t["cardline"]}"/>',
         f'<text x="{x + 20}" y="{y + 34}" font-family="{MONO}" font-size="15" font-weight="700" fill="{t["title"]}">M42_0034.fits</text>',
         f'<line x1="{x + 20}" y1="{y + 48}" x2="{x + w - 20}" y2="{y + 48}" stroke="{t["cardline"]}"/>']
    for i, (k, v, src) in enumerate(lines):
        ly = y + 72 + i * 17.5
        kc = t["key"] if src == raw else t["accent"]
        s.append(f'<text x="{x + 20}" y="{ly:.1f}" font-family="{MONO}" font-size="12.5" xml:space="preserve">'
                 f'<tspan fill="{kc}" font-weight="700">{k:<8}</tspan><tspan fill="{t["sub"]}">= </tspan>'
                 f'<tspan fill="{t["code"]}">{v}</tspan></text>')
    # Legende
    ly = y + h - 18
    s.append(f'<circle cx="{x + 26}" cy="{ly - 4}" r="4" fill="{t["key"]}"/>'
             f'<text x="{x + 36}" y="{ly}" font-family="{FONT}" font-size="12" fill="{t["sub"]}">{tr("aus dem RAW", "from the RAW")}</text>'
             f'<circle cx="{x + 146}" cy="{ly - 4}" r="4" fill="{t["accent"]}"/>'
             f'<text x="{x + 156}" y="{ly}" font-family="{FONT}" font-size="12" fill="{t["sub"]}">{tr("aus der GUI / N.I.N.A.", "from the GUI / N.I.N.A.")}</text>')
    return "".join(s)


def hero(theme):
    t = THEMES[theme]
    W, H = 1280, 440
    rnd = random.Random(42)
    stars = []
    for _ in range(110):
        sx, sy = rnd.uniform(0, W), rnd.uniform(0, H)
        if 610 < sx < 1250 and 40 < sy < 400:
            continue
        r = rnd.choice([0.6, 0.8, 1.0, 1.2, 1.6])
        stars.append(f'<circle cx="{sx:.0f}" cy="{sy:.0f}" r="{r}" fill="{t["star"]}" opacity="{rnd.uniform(0.25, 0.9):.2f}"/>')

    chips = [(tr("◉  Canon CR2 → FITS", "◉  Canon CR2 → FITS"), 180),
             (tr("✎  Metadaten per GUI", "✎  Metadata via GUI"), 182 if LANG == "de" else 172),
             (tr("◎  N.I.N.A.-Plugin", "◎  N.I.N.A. plugin"), 162)]
    chip_svg, cx = [], 72
    for label, cw in chips:
        chip_svg.append(f'<rect x="{cx}" y="320" width="{cw}" height="40" rx="20" fill="{t["chip"]}" stroke="{t["chipline"]}"/>'
                        f'<text x="{cx + cw / 2}" y="346" text-anchor="middle" font-size="15" font-weight="600" fill="{t["title"]}">{label}</text>')
        cx += cw + 12

    rx, ry = 640, 88
    fx, fy = 900, 70
    arrow = (f'<g stroke="{t["accent"]}" stroke-width="3" fill="none" stroke-linecap="round">'
             f'<path d="M{rx + 214} {ry + 124} L{fx - 16} {ry + 124}"/>'
             f'<path d="M{fx - 28} {ry + 112} L{fx - 14} {ry + 124} L{fx - 28} {ry + 136}"/></g>')

    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="t d">
  <title id="t">AstroRAW-o-Matic</title>
  <desc id="d">{tr("RAW-zu-FITS-Konverter für Astrofotografie: Canon-CR2-Bayer-Daten werden ohne Debayering in FITS mit 62 N.I.N.A.-kompatiblen Header-Keywords geschrieben.", "RAW-to-FITS converter for astrophotography: Canon CR2 Bayer data is written without debayering to FITS with 62 N.I.N.A.-compatible header keywords.")}</desc>
  <defs>
    <radialGradient id="glow" cx="0.78" cy="0.5" r="0.6"><stop offset="0" stop-color="{t["bg2"]}"/><stop offset="1" stop-color="{t["bg"]}"/></radialGradient>
    <filter id="sh" x="-10%" y="-10%" width="120%" height="130%"><feDropShadow dx="0" dy="10" stdDeviation="14" flood-color="{t["shadow"]}" flood-opacity="0.35"/></filter>
  </defs>
  <rect width="{W}" height="{H}" rx="24" fill="url(#glow)"/>
  <g>
    {"".join(stars)}
  </g>
  <g font-family="{FONT}">
    <text x="72" y="112" font-size="15" font-weight="700" letter-spacing="2.4" fill="{t["accent"]}">{tr("DSLR-RAW → FITS · RUST · CLI + GUI", "DSLR RAW → FITS · RUST · CLI + GUI")}</text>
    <text x="70" y="184" font-size="64" font-weight="800" letter-spacing="-1.8" fill="{t["title"]}">AstroRAW<tspan fill="{t["accent"]}">-o-</tspan>Matic</text>
    <text x="72" y="232" font-size="22" fill="{t["sub"]}">{tr("RAW zu FITS – mit echten Metadaten im Header.", "RAW to FITS – with real metadata in the header.")}</text>
    <text x="72" y="264" font-size="20" fill="{t["sub"]}">{tr("Mostly harmless RAW conversion.", "Mostly harmless RAW conversion.")}</text>
    {"".join(chip_svg)}
  </g>
  <g filter="url(#sh)">{raw_card(t, rx, ry)}</g>
  {arrow}
  <g filter="url(#sh)">{fits_card(t, fx, fy)}</g>
</svg>
'''


NAMES = {"de": "hero-{}.svg", "en": "hero-en-{}.svg"}
os.makedirs(OUT, exist_ok=True)
for LANG, name in NAMES.items():
    for th in THEMES:
        path = os.path.join(OUT, name.format(th))
        with open(path, "w", encoding="utf-8") as f:
            f.write(hero(th))
        print(path)
