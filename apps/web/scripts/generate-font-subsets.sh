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
    --no-hinting \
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
  --no-hinting \
  --layout-features="" \
  --drop-tables+=DSIG

ls -lh "$out_dir"
for f in "$out_dir"/*.ttf; do
  printf '%s: raw=%d gzip=%d\n' "$(basename "$f")" "$(wc -c < "$f")" "$(gzip -c "$f" | wc -c)"
done
