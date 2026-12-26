#!/usr/bin/env python3
"""ゲートアイコンの SVG と PNG を `apps/web/assets/icons/` に書き出す。
√X / S† / T† / QFT† は既存の SVG を変更せず、PNG だけを生成する。

使い方:
    python3 scripts/extract-gate-svg.py H
    python3 scripts/extract-gate-svg.py H Y Z + √X S S† T T† P RX RY RZ QFT QFT†
    python3 scripts/extract-gate-svg.py 0 1

設定:
    - 単一字ゲートは Geist Regular 400
    - "+" (X ゲートの本体) は Geist Medium 500
    - Write / Measurement 用の 0 / 1 は Geist Mono Regular
    - RX / RY / RZ は Geist Medium 500 の 2 文字を 0.46 倍で合成
    - QFT は Geist Medium 500 の 3 文字を 0.46 倍で合成
    - P は Qni の phase-gate.svg と同じ円 + 斜線の Φ アイコン
    - viewBox は 48×48 (apps/web/src/icons.rs の VIEWBOX)
    - 単一字グリフ高さは viewBox の 0.62 倍

依存:
    pip install --user --break-system-packages fonttools
    sudo apt install librsvg2-bin  # rsvg-convert。無い場合は ImageMagick の magick を使う。
"""

import os
import shutil
import subprocess
import sys
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.ttLib import TTFont

REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
FONTS_DIR = os.path.join(REPO_ROOT, "apps/web/assets")
OUT_DIR = os.path.join(REPO_ROOT, "apps/web/assets/icons")
VIEWBOX = 48.0
RASTER_SIZE = 256
GLYPH_RATIO = 0.62
MULTI_GLYPH_RATIO = 0.46

WEIGHT_FOR_CHAR = {
    "+": "Medium",
    "0": "MonoRegular",
    "1": "MonoRegular",
}
RATIO_FOR_CHAR = {
    "0": 0.58,
    "1": 0.58,
}
WEIGHT_FOR_TOKEN = {
    "RX": "Medium",
    "RY": "Medium",
    "RZ": "Medium",
    "RXX": "Medium",
    "RYY": "Medium",
    "RZZ": "Medium",
    "QFT": "Medium",
}
RATIO_FOR_TOKEN = {
    "RX": MULTI_GLYPH_RATIO,
    "RY": MULTI_GLYPH_RATIO,
    "RZ": MULTI_GLYPH_RATIO,
    "RXX": 0.44,
    "RYY": 0.44,
    "RZZ": 0.44,
    "QFT": 0.46,
}
DEFAULT_WEIGHT = "Regular"

FILENAME_FOR_TOKEN = {
    "+": "plus",
    "0": "digit0",
    "1": "digit1",
    "√X": "sqrtx",
    "S†": "sdagger",
    "T†": "tdagger",
    "QFT†": "qftdagger",
}

PNG_ONLY_TOKENS = {"+", "√X", "S†", "T†", "QFT†"}

SQRTX_ALIASES = {"√X", "sqrtx", "SqrtX", "SQRTX", "X^½"}
SDAGGER_ALIASES = {"S†", "sdagger", "SDagger", "SDAGGER"}
TDAGGER_ALIASES = {"T†", "tdagger", "TDagger", "TDAGGER"}
QFTDAGGER_ALIASES = {"QFT†", "qftdagger", "QftDagger", "QFTDAGGER"}
ROTATION_ALIASES = {
    "RX": "RX",
    "Rx": "RX",
    "rx": "RX",
    "RY": "RY",
    "Ry": "RY",
    "ry": "RY",
    "RZ": "RZ",
    "Rz": "RZ",
    "rz": "RZ",
    "RXX": "RXX",
    "Rxx": "RXX",
    "rxx": "RXX",
    "RYY": "RYY",
    "Ryy": "RYY",
    "ryy": "RYY",
    "RZZ": "RZZ",
    "Rzz": "RZZ",
    "rzz": "RZZ",
}

def normalize_token(token: str) -> str:
    if token in SQRTX_ALIASES:
        return "√X"
    if token in SDAGGER_ALIASES:
        return "S†"
    if token in TDAGGER_ALIASES:
        return "T†"
    if token in QFTDAGGER_ALIASES:
        return "QFT†"
    if token in ROTATION_ALIASES:
        return ROTATION_ALIASES[token]
    return token

def font_for_weight(weight: str) -> TTFont:
    if weight == "MonoRegular":
        return TTFont(os.path.join(FONTS_DIR, "GeistMono-Regular.ttf"))
    return TTFont(os.path.join(FONTS_DIR, f"Geist-{weight}.ttf"))

def glyph_path_and_box(char: str, weight: str):
    font = font_for_weight(weight)
    cmap = font.getBestCmap()
    glyph_name = cmap[ord(char)]
    glyph_set = font.getGlyphSet()
    glyph = glyph_set[glyph_name]
    box = font["glyf"][glyph_name]
    pen = SVGPathPen(glyph_set)
    glyph.draw(pen)
    return font, box, pen.getCommands()

def glyph_advance(char: str, weight: str) -> int:
    font = font_for_weight(weight)
    glyph_name = font.getBestCmap()[ord(char)]
    advance, _ = font["hmtx"].metrics[glyph_name]
    return advance

def transform_for_box(box, scale: float, left: float, top: float) -> str:
    ox = left - box.xMin * scale
    oy = top + box.yMax * scale
    return f"translate({ox:.3f} {oy:.3f}) scale({scale:.6f} {-scale:.6f})"

def path_element(char: str, weight: str, scale: float, left: float, top: float) -> str:
    _, box, path = glyph_path_and_box(char, weight)
    transform = transform_for_box(box, scale, left, top)
    return f'''  <g transform="{transform}">
    <path d="{path}" fill="currentColor"/>
  </g>'''

def single_glyph_svg(char: str) -> str:
    weight = WEIGHT_FOR_CHAR.get(char, DEFAULT_WEIGHT)
    font = font_for_weight(weight)
    _, box, _ = glyph_path_and_box(char, weight)

    scale = VIEWBOX * RATIO_FOR_CHAR.get(char, GLYPH_RATIO) / font["head"].unitsPerEm
    target_w = (box.xMax - box.xMin) * scale
    target_h = (box.yMax - box.yMin) * scale

    left = (VIEWBOX - target_w) / 2.0
    top = (VIEWBOX - target_h) / 2.0
    body = path_element(char, weight, scale, left, top)
    return svg_document(body)

def multi_glyph_body(text: str, weight: str, scale: float) -> str:
    glyphs = []
    cursor = 0
    min_x = float("inf")
    min_y = float("inf")
    max_x = float("-inf")
    max_y = float("-inf")
    for char in text:
        _, box, _ = glyph_path_and_box(char, weight)
        glyphs.append((char, box, cursor))
        min_x = min(min_x, cursor + box.xMin)
        max_x = max(max_x, cursor + box.xMax)
        min_y = min(min_y, box.yMin)
        max_y = max(max_y, box.yMax)
        cursor += glyph_advance(char, weight)

    union_w = (max_x - min_x) * scale
    union_h = (max_y - min_y) * scale
    origin_x = (VIEWBOX - union_w) / 2.0 - min_x * scale
    baseline_y = (VIEWBOX - union_h) / 2.0 + max_y * scale
    return "\n".join(
        path_element(
            char,
            weight,
            scale,
            origin_x + (cursor + box.xMin) * scale,
            baseline_y - box.yMax * scale,
        )
        for char, box, cursor in glyphs
    )

def multi_glyph_svg(text: str) -> str:
    weight = WEIGHT_FOR_TOKEN[text]
    font = font_for_weight(weight)
    scale = VIEWBOX * RATIO_FOR_TOKEN[text] / font["head"].unitsPerEm
    return svg_document(multi_glyph_body(text, weight, scale))

def phase_svg() -> str:
    return '''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48" fill="none">
  <path d="M18.2857 36L29.7143 12M16 24.5714C16 25.622 16.2069 26.6623 16.609 27.6329C17.011 28.6035 17.6003 29.4854 18.3431 30.2283C19.086 30.9712 19.9679 31.5604 20.9385 31.9625C21.9091 32.3645 22.9494 32.5714 24 32.5714C25.0506 32.5714 26.0909 32.3645 27.0615 31.9625C28.0321 31.5604 28.914 30.9712 29.6569 30.2283C30.3997 29.4854 30.989 28.6035 31.391 27.6329C31.7931 26.6623 32 25.622 32 24.5714C32 23.5209 31.7931 22.4806 31.391 21.51C30.989 20.5394 30.3997 19.6574 29.6569 18.9146C28.914 18.1717 28.0321 17.5824 27.0615 17.1804C26.0909 16.7784 25.0506 16.5714 24 16.5714C22.9494 16.5714 21.9091 16.7784 20.9385 17.1804C19.9679 17.5824 19.086 18.1717 18.3431 18.9146C17.6003 19.6574 17.011 20.5394 16.609 21.51C16.2069 22.4806 16 23.5209 16 24.5714Z" stroke="currentColor" stroke-width="2" stroke-linecap="round" vector-effect="non-scaling-stroke"/>
</svg>
'''

def svg_document(body: str) -> str:
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {VIEWBOX:.0f} {VIEWBOX:.0f}">
{body}
</svg>
'''

def extract(token: str) -> str:
    if token == "P":
        return phase_svg()
    if token in WEIGHT_FOR_TOKEN:
        return multi_glyph_svg(token)
    if len(token) == 1:
        return single_glyph_svg(token)
    raise ValueError(f"未対応トークン: {token!r}")

def render_png(svg_path: str, png_path: str) -> None:
    rsvg_convert = shutil.which("rsvg-convert")
    if rsvg_convert:
        subprocess.run(
            [rsvg_convert, "-w", str(RASTER_SIZE), "-h", str(RASTER_SIZE), svg_path, "-o", png_path],
            check=True,
        )
        return

    magick = shutil.which("magick")
    if magick:
        subprocess.run(
            [magick, svg_path, "-background", "none", "-resize", f"{RASTER_SIZE}x{RASTER_SIZE}", png_path],
            check=True,
        )
        return

    raise SystemExit("PNG 生成には rsvg-convert または magick が必要です")

def weight_description(token: str) -> str:
    if token == "P":
        return "Qni phase icon"
    if token in WEIGHT_FOR_TOKEN:
        return f"Geist {WEIGHT_FOR_TOKEN[token]} composite"
    if WEIGHT_FOR_CHAR.get(token) == "MonoRegular":
        return "Geist Mono Regular"
    return f"Geist {WEIGHT_FOR_CHAR.get(token, DEFAULT_WEIGHT)}"

def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)
    os.makedirs(OUT_DIR, exist_ok=True)
    for raw_token in sys.argv[1:]:
        token = normalize_token(raw_token)
        filename = FILENAME_FOR_TOKEN.get(token, token.lower())
        out_path = os.path.join(OUT_DIR, f"{filename}.svg")
        png_path = os.path.join(OUT_DIR, f"{filename}.png")
        if token in PNG_ONLY_TOKENS:
            render_png(out_path, png_path)
            print(
                f"wrote {os.path.relpath(png_path, REPO_ROOT)} from "
                f"{os.path.relpath(out_path, REPO_ROOT)}"
            )
            continue
        svg = extract(token)
        with open(out_path, "w") as f:
            f.write(svg)
        render_png(out_path, png_path)
        print(
            f"wrote {os.path.relpath(out_path, REPO_ROOT)} / "
            f"{os.path.relpath(png_path, REPO_ROOT)}  ({weight_description(token)})"
        )

if __name__ == "__main__":
    main()
