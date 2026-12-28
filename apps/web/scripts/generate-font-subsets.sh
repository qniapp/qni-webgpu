#!/usr/bin/env bash
# Regenerates the minimal font subsets embedded in the WebAssembly bundle.
# Full source fonts remain in apps/web/assets/ so subsets stay reproducible.
set -euo pipefail

web_dir="$(dirname "$(dirname "$(realpath "$0")")")"
assets_dir="$web_dir/assets"
out_dir="$assets_dir/subsets"
mkdir -p "$out_dir"

# Printable ASCII, Latin-1 supplement (deg, mul, div, fractions, accents),
# Greek pi/omega, dashes/quotes/dagger/bullet/ellipsis/chevrons, arrows, math.
GEIST_UNICODES="U+0020-007E,U+00A0-00FF,U+03A9,U+03C0,U+03C9,U+2013-2026,U+2039-203A,U+2190-2194,U+2212,U+221A,U+221E,U+2248,U+2260,U+2264,U+2265"

for font in Geist-Regular.ttf Geist-Medium.ttf GeistMono-Regular.ttf; do
  pyftsubset "$assets_dir/$font" \
    --unicodes="$GEIST_UNICODES" \
    --output-file="$out_dir/$font" \
    --layout-features="kern" \
    --drop-tables+=DSIG
done

# Minimal symbol fallback extracted from Hack Regular (MIT License) for glyphs
# missing from Geist (Greek letters like theta/phi/Phi, dropdown triangle,
# open circle, mathematical angle brackets U+27E8/U+27E9, tensor/xor).
hack_ttf="${HACK_TTF:-$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -name 'Hack-Regular.ttf' 2>/dev/null | head -n 1)}"
if [[ -z "$hack_ttf" || ! -f "$hack_ttf" ]]; then
  echo "error: Hack-Regular.ttf not found; set HACK_TTF=/path/to/Hack-Regular.ttf" >&2
  exit 1
fi

SYMBOL_UNICODES="U+0391-03A9,U+03B1-03C9,U+2295,U+2297,U+25B2-25C6,U+25E6,U+27E8,U+27E9"
pyftsubset "$hack_ttf" \
  --unicodes="$SYMBOL_UNICODES" \
  --output-file="$out_dir/QniSymbolFallback-Regular.ttf" \
  --layout-features="" \
  --drop-tables+=DSIG

# Minimal CJK UI subsets (Japanese + Simplified Chinese) extracted from
# Noto Sans CJK Regular (SIL OFL 1.1) covering every non-ASCII UI string
# literal in the Rust sources so hover popups render with zero latency or tofu.
noto_cjk_ttc="${NOTO_CJK_TTC:-/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc}"
if [[ ! -f "$noto_cjk_ttc" ]]; then
  echo "error: NotoSansCJK-Regular.ttc not found; set NOTO_CJK_TTC=/path/to/NotoSansCJK-Regular.ttc" >&2
  exit 1
fi

# Extract Japanese-only and Chinese-only UI characters separately so neither
# subset carries glyphs unused by its own locale.
read -r UI_JA_TEXT UI_ZH_TEXT < <(python3 - "$web_dir" << 'PY'
import os, re, sys
web_dir = sys.argv[1]

def extract_cjk(text):
    chars = set()
    for line in text.splitlines():
        code = line.split("//")[0]
        for ch in code:
            if ord(ch) >= 0x3000:
                chars.add(ch)
    return chars

ja = set()
zh = set()

# Built-in Japanese-only UI copy (placeholder)
for rel in ("src/render/circuit_blocks.rs",):
    ja |= extract_cjk(open(os.path.join(web_dir, rel), encoding="utf-8").read())

# Locale::Ja vs Locale::Zh arms in info.rs, locale.rs, and restart_button.rs
for rel in ("src/gates/info.rs", "src/locale.rs", "src/render/restart_button.rs"):
    text = open(os.path.join(web_dir, rel), encoding="utf-8").read()
    # Split out #[cfg(test)] so test fixtures do not pollute production subsets.
    prod = text.split("#[cfg(test)]")[0]
    for m in re.finditer(r'(Locale::Ja|Self::Ja)\s*=>([\s\S]*?)(?=(?:Locale::Zh|Self::Zh|Locale::En|Self::En)\s*=>|\Z)', prod):
        ja |= extract_cjk(m.group(2))
    for m in re.finditer(r'(Locale::Zh|Self::Zh)\s*=>([\s\S]*?)(?=\n\s*\}\n|\n\s*pub\(crate\)|\Z)', prod):
        zh |= extract_cjk(m.group(2))

print("".join(sorted(ja)), "".join(sorted(zh)))
PY
)

# Extract Japanese UI subset directly from the checked-in
# QniJapaneseFallback-Regular.otf so metrics match the full fallback identically,
# and Simplified Chinese UI subset from Noto Sans CJK SC (index 2).
pyftsubset "$assets_dir/QniJapaneseFallback-Regular.otf" \
  --text="$UI_JA_TEXT" \
  --output-file="$out_dir/QniUiJa-Regular.otf" \
  --layout-features="" \
  --drop-tables+=DSIG

pyftsubset "$noto_cjk_ttc" \
  --font-number=2 \
  --text="$UI_ZH_TEXT" \
  --output-file="$out_dir/QniUiZh-Regular.otf" \
  --layout-features="" \
  --drop-tables+=DSIG

ls -lh "$out_dir"
for f in "$out_dir"/*.ttf "$out_dir"/*.otf; do
  printf '%s: raw=%d gzip=%d\n' "$(basename "$f")" "$(wc -c < "$f")" "$(gzip -c "$f" | wc -c)"
done
