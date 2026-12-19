//! UI locale detection and localized copy for hover popups.

use crate::gates::GateInfo;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Locale {
    En,
    Ja,
    Zh,
}

impl Locale {
    /// Parses a BCP 47 language tag (e.g. `"ja"`, `"ja-JP"`, `"zh-CN"`, `"en-US"`).
    /// Traditional Chinese tags (`zh-Hant`, `zh-TW`, `zh-HK`, `zh-MO`) return
    /// `None` because only Simplified Chinese copy/glyphs are bundled.
    pub(crate) fn from_tag(tag: &str) -> Option<Self> {
        let mut parts = tag.trim().split(['-', '_']).map(str::to_ascii_lowercase);
        let primary = parts.next()?;
        match primary.as_str() {
            "ja" => Some(Self::Ja),
            "zh" => {
                if parts.any(|sub| matches!(sub.as_str(), "hant" | "tw" | "hk" | "mo")) {
                    None
                } else {
                    Some(Self::Zh)
                }
            }
            "en" => Some(Self::En),
            _ => None,
        }
    }

    /// Resolves the active locale from optional `<html lang>` and
    /// `navigator.language` tags.
    ///
    /// Embedded editors prefer the host page's `<html lang>` so a Japanese
    /// tutorial shows Japanese popups even on an English OS. The standalone
    /// app (`index.html` declares `<html lang="en">`) prefers the user's
    /// browser language (`navigator.language`) first.
    pub(crate) fn resolve(
        prefer_document_lang: bool,
        html_lang: Option<&str>,
        navigator_lang: Option<&str>,
    ) -> Self {
        let (first, second) = if prefer_document_lang {
            (html_lang, navigator_lang)
        } else {
            (navigator_lang, html_lang)
        };
        first
            .and_then(Self::from_tag)
            .or_else(|| second.and_then(Self::from_tag))
            .unwrap_or(Self::En)
    }

    /// Detects the active UI locale. Native builds always use English for
    /// deterministic snapshots.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn detect(_prefer_document_lang: bool) -> Self {
        Self::En
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn detect(prefer_document_lang: bool) -> Self {
        let Some(window) = web_sys::window() else {
            return Self::En;
        };
        let html_lang = window
            .document()
            .and_then(|doc| doc.document_element())
            .and_then(|el| el.get_attribute("lang"));
        let navigator_lang = window.navigator().language();
        Self::resolve(
            prefer_document_lang,
            html_lang.as_deref(),
            navigator_lang.as_deref(),
        )
    }

    pub(crate) fn metric_labels(self) -> [&'static str; 3] {
        match self {
            Self::En => ["Amplitude:", "Probability:", "Phase:"],
            Self::Ja => ["振幅:", "確率:", "位相:"],
            Self::Zh => ["振幅:", "概率:", "相位:"],
        }
    }

    pub(crate) fn ket_decimal_header(self, ket_binary: &str, decimal: u32) -> String {
        match self {
            Self::En => format!("|{ket_binary}⟩ decimal {decimal}"),
            Self::Ja => format!("|{ket_binary}⟩ 10進 {decimal}"),
            Self::Zh => format!("|{ket_binary}⟩ 十进制 {decimal}"),
        }
    }

    pub(crate) fn probability_subtitle(self, outcome: u32) -> String {
        match self {
            Self::En => format!("Probability if measured · k = {outcome}"),
            Self::Ja => format!("測定時の確率 · k = {outcome}"),
            Self::Zh => format!("测量概率 · k = {outcome}"),
        }
    }

    pub(crate) fn bloch_popup_title(self) -> &'static str {
        match self {
            Self::En => "Bloch sphere representation of local state",
            Self::Ja => "局所状態のブロッホ球表現",
            Self::Zh => "局部态的布洛赫球表示",
        }
    }

    pub(crate) fn comment_block_info(self) -> GateInfo {
        match self {
            Self::En => GateInfo {
                name: "Comment Block",
                paragraphs: &[
                    "Wraps circuit steps and labels them with a comment.",
                    "Does not change the state.",
                ],
                transitions: &[],
            },
            Self::Ja => GateInfo {
                name: "コメントブロック",
                paragraphs: &[
                    "回路の連続した列を囲み、コメントを付けます。",
                    "量子状態は変化しません。",
                ],
                transitions: &[],
            },
            Self::Zh => GateInfo {
                name: "注释块",
                paragraphs: &["框选连续的电路步骤并添加注释。", "不会改变量子态。"],
                transitions: &[],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_tag_parses_japanese_region_tag() {
        assert_eq!(Locale::from_tag("ja-JP"), Some(Locale::Ja));
    }

    #[test]
    fn from_tag_parses_chinese_simplified_tag() {
        assert_eq!(Locale::from_tag("zh-CN"), Some(Locale::Zh));
    }

    #[test]
    fn from_tag_rejects_traditional_chinese_region_tag() {
        assert_eq!(Locale::from_tag("zh-TW"), None);
    }

    #[test]
    fn from_tag_parses_english_tag_case_insensitively() {
        assert_eq!(Locale::from_tag("EN_US"), Some(Locale::En));
    }

    #[test]
    fn from_tag_returns_none_for_unsupported_language() {
        assert_eq!(Locale::from_tag("fr-FR"), None);
    }

    #[test]
    fn embed_resolve_prefers_document_lang_over_navigator_lang() {
        assert_eq!(Locale::resolve(true, Some("ja"), Some("en-US")), Locale::Ja);
    }

    #[test]
    fn standalone_resolve_prefers_navigator_lang_over_document_lang() {
        assert_eq!(
            Locale::resolve(false, Some("en"), Some("zh-CN")),
            Locale::Zh
        );
    }

    #[test]
    fn resolve_falls_back_to_navigator_when_document_lang_is_unsupported() {
        assert_eq!(Locale::resolve(true, Some("fr"), Some("ja-JP")), Locale::Ja);
    }

    #[test]
    fn resolve_defaults_to_english_when_both_tags_are_unsupported() {
        assert_eq!(Locale::resolve(true, Some("fr"), Some("de")), Locale::En);
    }

    #[test]
    fn japanese_ket_decimal_header_formats_binary_and_decimal() {
        assert_eq!(Locale::Ja.ket_decimal_header("011", 3), "|011⟩ 10進 3");
    }

    #[test]
    fn chinese_ket_decimal_header_formats_binary_and_decimal() {
        assert_eq!(Locale::Zh.ket_decimal_header("011", 3), "|011⟩ 十进制 3");
    }

    #[test]
    fn japanese_probability_subtitle_formats_outcome() {
        assert_eq!(Locale::Ja.probability_subtitle(2), "測定時の確率 · k = 2");
    }

    #[test]
    fn chinese_probability_subtitle_formats_outcome() {
        assert_eq!(Locale::Zh.probability_subtitle(2), "测量概率 · k = 2");
    }
}
