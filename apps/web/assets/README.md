# Font assets

- `Geist-*.ttf`: Geist Sans by Vercel, SIL Open Font License 1.1.
- `GeistMono-Regular.ttf`: Geist Mono by Vercel, SIL Open Font License 1.1.
- `QniJapaneseFallback-Regular.otf`: CP932/JIS subset generated from Noto Sans CJK JP Regular by Google / Adobe, SIL Open Font License 1.1. The generated subset uses QNI-specific names and is loaded on demand on wasm32 as an egui fallback so Japanese circuit names and comment blocks render instead of tofu without inflating the initial wasm payload.
- `subsets/Geist-*.ttf`, `subsets/GeistMono-Regular.ttf`: Minimal ASCII + math/symbol subsets generated from Geist via `scripts/generate-font-subsets.sh`.
- `subsets/QniSymbolFallback-Regular.ttf`: Minimal symbol subset (Greek letters, angle brackets `⟨` `⟩`, math/UI symbols missing from Geist) extracted from Hack Regular (MIT License) via `scripts/generate-font-subsets.sh`.
- `subsets/QniUiJa-Regular.otf`, `subsets/QniUiZh-Regular.otf`: Minimal Japanese and Simplified Chinese UI subsets extracted from Noto Sans CJK JP / SC Regular (SIL Open Font License 1.1) via `scripts/generate-font-subsets.sh`, covering every localized hover popup and built-in UI string so they render with zero latency or tofu.
