use std::sync::Arc;

use eframe::egui;

use crate::locale::Locale;

const JAPANESE_FALLBACK_BASELINE_SHIFT: f32 = -0.081;

#[cfg(target_arch = "wasm32")]
const JAPANESE_FALLBACK_ASSET_NAME: &str = "QniJapaneseFallback-Regular.otf";

fn is_in_embedded_subsets(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{00FF}'
            | '\u{0391}'..='\u{03A9}'
            | '\u{03B1}'..='\u{03C9}'
            | '\u{2013}'..='\u{2014}'
            | '\u{2017}'..='\u{2024}'
            | '\u{2026}'
            | '\u{2039}'..='\u{203A}'
            | '\u{2190}'..='\u{2194}'
            | '\u{2212}'
            | '\u{221A}'
            | '\u{221E}'
            | '\u{2248}'
            | '\u{2260}'
            | '\u{2264}'
            | '\u{2265}'
            | '\u{2295}'
            | '\u{2297}'
            | '\u{25B2}'..='\u{25C6}'
            | '\u{25E6}'
            | '\u{27E8}'
            | '\u{27E9}'
    )
}

pub(crate) fn text_needs_japanese_fallback(text: &str) -> bool {
    text.chars().any(|ch| !is_in_embedded_subsets(ch))
}

#[cfg(any(target_arch = "wasm32", test))]
fn validate_font_bytes(bytes: &[u8]) -> Result<(), String> {
    skrifa::FontRef::from_index(bytes, 0)
        .map(|_| ())
        .map_err(|error| format!("invalid TTF/OTF font: {error}"))
}

fn tweak_cjk_font(font: egui::FontData) -> Arc<egui::FontData> {
    Arc::new(font.tweak(egui::FontTweak {
        y_offset_factor: JAPANESE_FALLBACK_BASELINE_SHIFT,
        ..Default::default()
    }))
}

fn build_fonts(
    locale: Locale,
    japanese_fallback: Option<Arc<egui::FontData>>,
) -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "symbol_fallback".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/subsets/QniSymbolFallback-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "geist_regular".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/subsets/Geist-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "geist_medium".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/subsets/Geist-Medium.ttf"
        ))),
    );
    fonts.font_data.insert(
        "geist_mono".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/subsets/GeistMono-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "qni_ui_ja".to_owned(),
        tweak_cjk_font(egui::FontData::from_static(include_bytes!(
            "../assets/subsets/QniUiJa-Regular.otf"
        ))),
    );
    fonts.font_data.insert(
        "qni_ui_zh".to_owned(),
        tweak_cjk_font(egui::FontData::from_static(include_bytes!(
            "../assets/subsets/QniUiZh-Regular.otf"
        ))),
    );

    let mut proportional = vec!["geist_regular".to_owned()];
    let mut monospace = vec!["geist_mono".to_owned()];
    let push_both = |prop: &mut Vec<String>, mono: &mut Vec<String>, name: &str| {
        prop.push(name.to_owned());
        mono.push(name.to_owned());
    };
    if let Some(jp) = japanese_fallback {
        fonts
            .font_data
            .insert("qni_japanese_fallback".to_owned(), jp);
        match locale {
            Locale::Zh => {
                push_both(&mut proportional, &mut monospace, "qni_ui_zh");
                push_both(&mut proportional, &mut monospace, "qni_ui_ja");
                push_both(&mut proportional, &mut monospace, "qni_japanese_fallback");
            }
            Locale::En | Locale::Ja => {
                push_both(&mut proportional, &mut monospace, "qni_japanese_fallback");
                push_both(&mut proportional, &mut monospace, "qni_ui_ja");
                push_both(&mut proportional, &mut monospace, "qni_ui_zh");
            }
        }
    } else {
        match locale {
            Locale::Zh => {
                push_both(&mut proportional, &mut monospace, "qni_ui_zh");
                push_both(&mut proportional, &mut monospace, "qni_ui_ja");
            }
            Locale::En | Locale::Ja => {
                push_both(&mut proportional, &mut monospace, "qni_ui_ja");
                push_both(&mut proportional, &mut monospace, "qni_ui_zh");
            }
        }
    }
    push_both(&mut proportional, &mut monospace, "symbol_fallback");

    fonts
        .families
        .insert(egui::FontFamily::Proportional, proportional);
    fonts
        .families
        .insert(egui::FontFamily::Monospace, monospace);
    fonts.families.insert(
        egui::FontFamily::Name("geist-medium".into()),
        vec!["geist_medium".to_owned()],
    );
    fonts
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn initial_fonts(locale: Locale) -> egui::FontDefinitions {
    let jp = tweak_cjk_font(egui::FontData::from_static(include_bytes!(
        "../assets/QniJapaneseFallback-Regular.otf"
    )));
    build_fonts(locale, Some(jp))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn ensure_loaded(_ctx: &egui::Context, _locale: Locale) -> bool {
    true
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::cell::RefCell;
    use std::sync::Arc;

    use eframe::egui;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    use super::{build_fonts, tweak_cjk_font, validate_font_bytes, JAPANESE_FALLBACK_ASSET_NAME};
    use crate::locale::Locale;

    enum SharedJapaneseFont {
        Idle,
        Loading(Vec<(egui::Context, Locale)>),
        Loaded(Arc<egui::FontData>),
        Failed,
    }

    thread_local! {
        static FONT_STATE: RefCell<SharedJapaneseFont> = const {
            RefCell::new(SharedJapaneseFont::Idle)
        };
        static FONT_URL: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    pub(crate) fn set_asset_url(url: String) {
        FONT_URL.with(|slot| {
            *slot.borrow_mut() = Some(url);
        });
    }

    fn resolve_asset_url() -> String {
        FONT_URL.with(|slot| {
            slot.borrow()
                .clone()
                .unwrap_or_else(|| JAPANESE_FALLBACK_ASSET_NAME.to_owned())
        })
    }

    pub(crate) fn initial_fonts(locale: Locale) -> egui::FontDefinitions {
        let cached = FONT_STATE.with(|slot| match &*slot.borrow() {
            SharedJapaneseFont::Loaded(font) => Some(Arc::clone(font)),
            _ => None,
        });
        build_fonts(locale, cached)
    }

    pub(crate) fn ensure_loaded(ctx: &egui::Context, locale: Locale) -> bool {
        let should_spawn = FONT_STATE.with(|slot| {
            let mut state = slot.borrow_mut();
            match &mut *state {
                SharedJapaneseFont::Loaded(font) => {
                    ctx.set_fonts(build_fonts(locale, Some(Arc::clone(font))));
                    ctx.request_repaint();
                    Some(true)
                }
                SharedJapaneseFont::Failed => Some(true),
                SharedJapaneseFont::Loading(waiters) => {
                    if !waiters.iter().any(|(existing, _)| existing == ctx) {
                        waiters.push((ctx.clone(), locale));
                    }
                    Some(false)
                }
                SharedJapaneseFont::Idle => {
                    *state = SharedJapaneseFont::Loading(vec![(ctx.clone(), locale)]);
                    None
                }
            }
        });
        if let Some(done) = should_spawn {
            return done;
        }
        let url = resolve_asset_url();
        wasm_bindgen_futures::spawn_local(async move {
            match fetch_font_bytes(&url).await {
                Ok(bytes) => {
                    let font = tweak_cjk_font(egui::FontData::from_owned(bytes));
                    let waiters = FONT_STATE.with(|slot| {
                        let prev = slot.replace(SharedJapaneseFont::Loaded(Arc::clone(&font)));
                        match prev {
                            SharedJapaneseFont::Loading(waiters) => waiters,
                            _ => Vec::new(),
                        }
                    });
                    for (waiter, waiter_locale) in waiters {
                        waiter.set_fonts(build_fonts(waiter_locale, Some(Arc::clone(&font))));
                        waiter.request_repaint();
                    }
                }
                Err(error) => {
                    FONT_STATE.with(|slot| {
                        *slot.borrow_mut() = SharedJapaneseFont::Failed;
                    });
                    web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(&format!(
                        "Failed to load Japanese fallback font from {url}: {error}"
                    )));
                }
            }
        });
        false
    }

    async fn fetch_font_bytes(url: &str) -> Result<Vec<u8>, String> {
        let window = web_sys::window().ok_or_else(|| "window is unavailable".to_owned())?;
        let resp_value = JsFuture::from(window.fetch_with_str(url))
            .await
            .map_err(|err| format!("{err:?}"))?;
        let resp: web_sys::Response = resp_value
            .dyn_into()
            .map_err(|_| "fetch did not return a Response".to_owned())?;
        if !resp.ok() {
            return Err(format!("HTTP {}", resp.status()));
        }
        let buf_promise = resp.array_buffer().map_err(|err| format!("{err:?}"))?;
        let buf = JsFuture::from(buf_promise)
            .await
            .map_err(|err| format!("{err:?}"))?;
        let bytes = js_sys::Uint8Array::new(&buf).to_vec();
        validate_font_bytes(&bytes)?;
        Ok(bytes)
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use wasm::{ensure_loaded, initial_fonts, set_asset_url};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_response_is_not_a_font() {
        assert!(validate_font_bytes(b"<!doctype html><title>QNI</title>").is_err());
    }

    #[test]
    fn bundled_japanese_fallback_is_a_font() {
        let bytes = include_bytes!("../assets/QniJapaneseFallback-Regular.otf");
        assert!(validate_font_bytes(bytes).is_ok());
    }

    #[test]
    fn ascii_and_math_symbols_do_not_require_japanese_fallback() {
        assert!(!text_needs_japanese_fallback(
            "Bell pair |0⟩⟨0| QFT† π/2 −1 × ÷ ° ∞ …"
        ));
    }

    #[test]
    fn horizontal_bar_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("―"));
    }

    #[test]
    fn double_vertical_line_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("‖"));
    }

    #[test]
    fn two_dot_leader_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("‥"));
    }

    #[test]
    fn hiragana_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("量子もつれ"));
    }

    #[test]
    fn katakana_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("ベルペア"));
    }

    #[test]
    fn fullwidth_punctuation_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("回路（テスト）"));
    }

    #[test]
    fn cp932_symbol_below_cjk_block_requires_japanese_fallback() {
        assert!(text_needs_japanese_fallback("★Bell"));
    }

    #[test]
    fn base_fonts_omit_japanese_fallback_when_absent() {
        let fonts = build_fonts(Locale::Ja, None);
        assert!(!fonts.font_data.contains_key("qni_japanese_fallback"));
    }

    #[test]
    fn japanese_locale_prefers_japanese_ui_subset_before_chinese() {
        let fonts = build_fonts(Locale::Ja, None);
        assert_eq!(
            fonts.families.get(&egui::FontFamily::Proportional),
            Some(&vec![
                "geist_regular".to_owned(),
                "qni_ui_ja".to_owned(),
                "qni_ui_zh".to_owned(),
                "symbol_fallback".to_owned(),
            ])
        );
    }

    #[test]
    fn chinese_locale_prefers_chinese_ui_subset_before_japanese() {
        let fonts = build_fonts(Locale::Zh, None);
        assert_eq!(
            fonts.families.get(&egui::FontFamily::Proportional),
            Some(&vec![
                "geist_regular".to_owned(),
                "qni_ui_zh".to_owned(),
                "qni_ui_ja".to_owned(),
                "symbol_fallback".to_owned(),
            ])
        );
    }

    #[test]
    fn monospace_fonts_with_japanese_place_full_fallback_ahead_of_chinese_subset() {
        let jp = tweak_cjk_font(egui::FontData::from_static(&[]));
        let fonts = build_fonts(Locale::Ja, Some(jp));
        assert_eq!(
            fonts.families.get(&egui::FontFamily::Monospace),
            Some(&vec![
                "geist_mono".to_owned(),
                "qni_japanese_fallback".to_owned(),
                "qni_ui_ja".to_owned(),
                "qni_ui_zh".to_owned(),
                "symbol_fallback".to_owned(),
            ])
        );
    }
}
