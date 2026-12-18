import math
from io import BytesIO
from pathlib import Path
import cairosvg
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "assets" / "icons"
LOGOS = ROOT / "assets" / "logos"
FONT = ROOT / "assets" / "fonts" / "geist-sans" / "geist-sans-latin-700-normal.woff"

def mark(fg, bg):
    px, py = 236.0, 336.0
    parts = []
    angles = [-68, -52, -36, -20, -4, 12, 28, 44, 60]
    for i, a in enumerate(angles):
        op = 1.0 if i % 2 == 0 else 0.5
        parts.append(
            f'<rect x="{px-11}" y="{py-196}" width="22" height="132" rx="7" fill="{fg}" fill-opacity="{op}" transform="rotate({a} {px} {py})"/>'
        )
    parts.append(f'<ellipse cx="{px}" cy="{py+6}" rx="112" ry="64" fill="{fg}"/>')
    parts.append(f'<path d="M318 310 C362 316 392 340 398 368 C372 388 330 392 300 384 Z" fill="{fg}"/>')
    parts.append(f'<circle cx="372" cy="352" r="7" fill="{bg}"/>')
    parts.append(f'<circle cx="396" cy="366" r="9" fill="{bg}" fill-opacity="0"/>')
    return "\n".join(parts)

def svg_mark_only(fg, bg):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">\n{mark(fg, bg)}\n</svg>\n'

def svg_icon(fg, bg, border=None):
    stroke = f' stroke="{border}" stroke-opacity="0.18" stroke-width="4"' if border else ""
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">\n'
        f'<rect x="8" y="8" width="496" height="496" rx="116" fill="{bg}"{stroke}/>\n'
        f'<g transform="translate(256 262) scale(0.78) translate(-256 -262)">\n{mark(fg, bg)}\n</g>\n</svg>\n'
    )

def text_path(text, size, tracking=-0.02):
    font = TTFont(str(FONT))
    gs = font.getGlyphSet()
    cmap = font.getBestCmap()
    upm = font["head"].unitsPerEm
    scale = size / upm
    x = 0.0
    d = []
    for ch in text:
        gn = cmap[ord(ch)]
        pen = SVGPathPen(gs)
        tp = TransformPen(pen, (scale, 0, 0, -scale, x, 0))
        gs[gn].draw(tp)
        d.append(pen.getCommands())
        x += gs[gn].width * scale + tracking * size
    return " ".join(d), x

def svg_lockup(fg, bg):
    d, w = text_path("pagehog", 150)
    total = 460 + w + 24
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total:.0f} 512" width="{total:.0f}" height="512">\n'
        f'{mark(fg, bg)}\n'
        f'<path transform="translate(450 330)" d="{d}" fill="{fg}"/>\n</svg>\n'
    )

files = {
    LOGOS / "pagehog-mark-dark.svg": svg_mark_only("#FFFFFF", "#000000"),
    LOGOS / "pagehog-mark-light.svg": svg_mark_only("#000000", "#FFFFFF"),
    LOGOS / "pagehog-logo-dark.svg": svg_lockup("#FFFFFF", "#000000"),
    LOGOS / "pagehog-logo-light.svg": svg_lockup("#000000", "#FFFFFF"),
    ICONS / "pagehog-icon-dark.svg": svg_icon("#FFFFFF", "#000000"),
    ICONS / "pagehog-icon-light.svg": svg_icon("#000000", "#FFFFFF", border="#000000"),
}
for p, s in files.items():
    p.write_text(s, encoding="utf-8")

sizes = [16, 24, 32, 48, 64, 128, 256, 512, 1024]
for variant in ("dark", "light"):
    src = (ICONS / f"pagehog-icon-{variant}.svg").read_bytes()
    for s in sizes:
        cairosvg.svg2png(bytestring=src, write_to=str(ICONS / f"pagehog-icon-{variant}-{s}.png"), output_width=s, output_height=s)

for variant in ("dark", "light"):
    for kind in ("logo", "mark"):
        src = (LOGOS / f"pagehog-{kind}-{variant}.svg").read_bytes()
        cairosvg.svg2png(bytestring=src, write_to=str(LOGOS / f"pagehog-{kind}-{variant}.png"), output_height=512)

ico_src = Image.open(ICONS / "pagehog-icon-dark-256.png").convert("RGBA")
ico_src.save(ICONS / "pagehog.ico", format="ICO", sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
fav = Image.open(ICONS / "pagehog-icon-dark-64.png").convert("RGBA")
fav.save(ICONS / "favicon.ico", format="ICO", sizes=[(16,16),(32,32),(48,48),(64,64)])
print("done")
