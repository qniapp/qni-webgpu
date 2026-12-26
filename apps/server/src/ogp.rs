use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::{Arc, Mutex};

use lru::LruCache;
use resvg::tiny_skia::Pixmap;
use resvg::usvg::{self, fontdb, Options, Tree};
use serde_json::Value;

pub(crate) const OGP_WIDTH: u32 = 1200;
pub(crate) const OGP_HEIGHT: u32 = 630;
pub(crate) const MAX_CIRCUIT_JSON_BYTES: usize = 32 * 1024;
const OGP_CACHE_CAPACITY: usize = 256;
const MAX_VISIBLE_WIRES: usize = 8;
const MAX_VISIBLE_COLS: usize = 16;

const COLOR_BG: &str = "#FFFCF0";
const COLOR_BG_2: &str = "#F2F0E5";
const COLOR_UI: &str = "#E6E4D9";
const COLOR_UI_2: &str = "#DAD8CE";
const COLOR_TX_3: &str = "#B7B5AC";
const COLOR_TX_2: &str = "#6F6E69";
const COLOR_TX: &str = "#100F0F";
const COLOR_RED_600: &str = "#AF3029";
const COLOR_ORANGE_600: &str = "#BC5215";
const COLOR_GREEN_600: &str = "#66800B";
const COLOR_CYAN_400: &str = "#3AA99F";
const COLOR_CYAN_600: &str = "#24837B";
const COLOR_BLUE_200: &str = "#92BFDB";
const COLOR_BLUE_400: &str = "#4385BE";
const COLOR_BLUE_600: &str = "#205EA6";
const COLOR_PURPLE_600: &str = "#5E409D";

const PARAM_ACCENT_COLORS: [&str; 5] = [
    COLOR_BLUE_600,
    COLOR_ORANGE_600,
    COLOR_PURPLE_600,
    COLOR_CYAN_600,
    COLOR_GREEN_600,
];

const ICON_H: &str = include_str!("../../web/assets/icons/h.svg");
const ICON_PLUS: &str = include_str!("../../web/assets/icons/plus.svg");
const ICON_Y: &str = include_str!("../../web/assets/icons/y.svg");
const ICON_Z: &str = include_str!("../../web/assets/icons/z.svg");
const ICON_SQRTX: &str = include_str!("../../web/assets/icons/sqrtx.svg");
const ICON_SQRTXDAGGER: &str = include_str!("../../web/assets/icons/sqrtxdagger.svg");
const ICON_SQRTY: &str = include_str!("../../web/assets/icons/sqrty.svg");
const ICON_SQRTYDAGGER: &str = include_str!("../../web/assets/icons/sqrtydagger.svg");
const ICON_QUARTERX: &str = include_str!("../../web/assets/icons/quarterx.svg");
const ICON_QUARTERXDAGGER: &str = include_str!("../../web/assets/icons/quarterxdagger.svg");
const ICON_QUARTERY: &str = include_str!("../../web/assets/icons/quartery.svg");
const ICON_QUARTERYDAGGER: &str = include_str!("../../web/assets/icons/quarterydagger.svg");
const ICON_S: &str = include_str!("../../web/assets/icons/s.svg");
const ICON_SDAGGER: &str = include_str!("../../web/assets/icons/sdagger.svg");
const ICON_T: &str = include_str!("../../web/assets/icons/t.svg");
const ICON_TDAGGER: &str = include_str!("../../web/assets/icons/tdagger.svg");
const ICON_P: &str = include_str!("../../web/assets/icons/p.svg");
const ICON_RX: &str = include_str!("../../web/assets/icons/rx.svg");
const ICON_RY: &str = include_str!("../../web/assets/icons/ry.svg");
const ICON_RZ: &str = include_str!("../../web/assets/icons/rz.svg");
const ICON_RXX: &str = include_str!("../../web/assets/icons/rxx.svg");
const ICON_RYY: &str = include_str!("../../web/assets/icons/ryy.svg");
const ICON_RZZ: &str = include_str!("../../web/assets/icons/rzz.svg");
const ICON_QFT: &str = include_str!("../../web/assets/icons/qft.svg");
const ICON_QFTDAGGER: &str = include_str!("../../web/assets/icons/qftdagger.svg");
const ICON_REVERSE: &str = include_str!("../../web/assets/icons/reverse.svg");
const ICON_PHASEGRADIENT: &str = include_str!("../../web/assets/icons/phasegradient.svg");
const ICON_DIGIT0: &str = include_str!("../../web/assets/icons/digit0.svg");
const ICON_DIGIT1: &str = include_str!("../../web/assets/icons/digit1.svg");

const DEFAULT_BELL_JSON: &str = r#"{"cols":[["|0>","|0>"],["H",1],["•","X"],["Bloch","Bloch"]]}"#;

pub(crate) struct OgpRenderer {
    fontdb: Arc<fontdb::Database>,
    cache: Mutex<LruCache<String, Arc<Vec<u8>>>>,
    default_png: Arc<Vec<u8>>,
}

impl OgpRenderer {
    pub(crate) fn new(web_root: &Path) -> Result<Self, String> {
        let mut db = fontdb::Database::new();
        load_fonts(&mut db, web_root);
        let fontdb = Arc::new(db);
        let default_png = Arc::new(render_card_png(&fontdb, DEFAULT_BELL_JSON, true)?);
        let cap = NonZeroUsize::new(OGP_CACHE_CAPACITY).expect("non-zero cache capacity");
        Ok(Self {
            fontdb,
            cache: Mutex::new(LruCache::new(cap)),
            default_png,
        })
    }

    pub(crate) fn default_png(&self) -> Arc<Vec<u8>> {
        Arc::clone(&self.default_png)
    }

    pub(crate) fn render_circuit_png(&self, raw_json: &str) -> Result<Arc<Vec<u8>>, String> {
        if raw_json.len() > MAX_CIRCUIT_JSON_BYTES {
            return Err("circuit JSON exceeds maximum size".to_string());
        }
        if let Ok(mut cache) = self.cache.lock() {
            if let Some(hit) = cache.get(raw_json) {
                return Ok(Arc::clone(hit));
            }
        }

        let png = Arc::new(render_card_png(&self.fontdb, raw_json, false)?);
        if let Ok(mut cache) = self.cache.lock() {
            cache.put(raw_json.to_string(), Arc::clone(&png));
        }
        Ok(png)
    }
}

fn load_fonts(db: &mut fontdb::Database, web_root: &Path) {
    let font_files = [
        "Geist-Regular.ttf",
        "Geist-Bold.ttf",
        "GeistMono-Regular.ttf",
        "QniJapaneseFallback-Regular.otf",
    ];
    let fallback_assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/assets");
    let mut loaded_any = false;
    for name in font_files {
        let candidate = web_root.join(name);
        let path = if candidate.is_file() {
            candidate
        } else {
            fallback_assets.join(name)
        };
        if let Ok(bytes) = fs::read(&path) {
            db.load_font_data(bytes);
            loaded_any = true;
        }
    }
    if !loaded_any {
        db.load_system_fonts();
    }
}

#[derive(Debug)]
struct ParsedCircuit {
    title: Option<String>,
    params: BTreeMap<String, String>,
    cols: Vec<Vec<ParsedCell>>,
    blocks: Vec<CircuitBlock>,
    total_wires: usize,
    total_cols: usize,
}

#[derive(Debug)]
struct CircuitBlock {
    label: String,
    start_col: usize,
    end_col: usize,
}

#[derive(Debug, Clone)]
struct ParsedCell {
    wire: usize,
    span: usize,
    kind: CellKind,
    label: String,
    icon_svg: Option<&'static str>,
    sub_label: Option<String>,
    flag: Option<String>,
    is_write_flag: bool,
    rzz_key: Option<String>,
    phase_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellKind {
    Control,
    AntiControl,
    Swap,
    NotX,
    Phase,
    Write0,
    Write1,
    WriteEquatorial,
    Measure,
    Rzz,
    Bloch,
    ProbDisplay,
    AmpDisplay,
    DensityDisplay,
    PostSelect,
    Standard,
}

fn parse_circuit(raw_json: &str) -> Result<ParsedCircuit, String> {
    let value: Value = serde_json::from_str(raw_json).map_err(|e| format!("invalid JSON: {e}"))?;
    let obj = value
        .as_object()
        .ok_or_else(|| "circuit JSON must be an object".to_string())?;
    let cols_val = obj
        .get("cols")
        .and_then(Value::as_array)
        .ok_or_else(|| "circuit JSON missing cols array".to_string())?;

    let title = obj
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut params = BTreeMap::new();
    if let Some(map) = obj.get("params").and_then(Value::as_object) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                params.insert(k.clone(), s.replace('_', "/"));
            }
        }
    }

    let mut cols: Vec<Vec<ParsedCell>> = Vec::new();
    let mut blocks: Vec<CircuitBlock> = Vec::new();
    let mut open_block: Option<(String, usize)> = None;
    let mut max_wire: usize = 0;

    for col_val in cols_val {
        let Some(entries) = col_val.as_array() else {
            continue;
        };
        if entries.len() == 1 {
            if let Some(tok) = entries[0].as_str() {
                if tok.starts_with('{') && tok.len() > 1 {
                    let label = tok[1..].trim().to_string();
                    open_block = Some((label, cols.len()));
                    continue;
                }
                if tok == "}" {
                    if let Some((label, start_col)) = open_block.take() {
                        if cols.len() > start_col {
                            blocks.push(CircuitBlock {
                                label,
                                start_col,
                                end_col: cols.len() - 1,
                            });
                        }
                    }
                    continue;
                }
            }
        }

        let mut parsed_col = Vec::new();
        for (wire, cell_val) in entries.iter().enumerate() {
            let Some(tok) = cell_val.as_str() else {
                continue;
            };
            if tok.is_empty() || tok == "1" {
                continue;
            }
            let cell = parse_token(tok, wire);
            max_wire = max_wire.max(wire + cell.span);
            parsed_col.push(cell);
        }
        cols.push(parsed_col);
    }

    if let Some((label, start_col)) = open_block {
        if cols.len() > start_col {
            blocks.push(CircuitBlock {
                label,
                start_col,
                end_col: cols.len() - 1,
            });
        }
    }

    let total_wires = max_wire.max(1);
    let total_cols = cols.len();
    Ok(ParsedCircuit {
        title,
        params,
        cols,
        blocks,
        total_wires,
        total_cols,
    })
}

fn parse_token(token: &str, wire: usize) -> ParsedCell {
    let projector_label = match token {
        "|0⟩⟨0|" | "|0><0|" => Some("0"),
        "|1⟩⟨1|" | "|1><1|" => Some("1"),
        "|+⟩⟨+|" | "|+><+|" => Some("+"),
        "|-⟩⟨-|" | "|-><-|" => Some("−"),
        "|i⟩⟨i|" | "|i><i|" | "|X><X|" => Some("i"),
        "|-i⟩⟨-i|" | "|-i><-i|" | "|/><|" => Some("−i"),
        _ => None,
    };
    let (base_tok, flag, is_write_flag) = if projector_label.is_some() {
        (token, None, false)
    } else if let Some((left, right)) = token.split_once('<') {
        (left, Some(right.to_string()), false)
    } else if let Some((left, right)) = token.split_once('>') {
        if left.starts_with("Measure") {
            (left, Some(right.to_string()), true)
        } else {
            (token, None, false)
        }
    } else {
        (token, None, false)
    };

    let (head, angle) = if let Some(idx) = base_tok.find('(') {
        if base_tok.ends_with(')') && idx + 1 < base_tok.len() {
            (
                &base_tok[..idx],
                Some(base_tok[idx + 1..base_tok.len() - 1].replace('_', "/")),
            )
        } else {
            (base_tok, None)
        }
    } else {
        (base_tok, None)
    };

    let make = |kind: CellKind,
                span: usize,
                label: &str,
                icon_svg: Option<&'static str>,
                sub_label: Option<String>,
                rzz_key: Option<String>,
                phase_key: Option<String>| ParsedCell {
        wire,
        span,
        kind,
        label: label.to_string(),
        icon_svg,
        sub_label,
        flag: flag.clone(),
        is_write_flag,
        rzz_key,
        phase_key,
    };

    if let Some(label) = projector_label {
        return make(CellKind::PostSelect, 1, label, None, None, None, None);
    }

    match head {
        "•" => make(CellKind::Control, 1, "", None, None, None, None),
        "◦" => make(CellKind::AntiControl, 1, "", None, None, None, None),
        "•x" | "⊖" => make(CellKind::Control, 1, "X", None, None, None, None),
        "◦x" | "⊕" => make(CellKind::AntiControl, 1, "X", None, None, None, None),
        "•y" | "(/)" => make(CellKind::Control, 1, "Y", None, None, None, None),
        "◦y" | "⊗" => make(CellKind::AntiControl, 1, "Y", None, None, None, None),
        "Swap" => make(CellKind::Swap, 1, "", None, None, None, None),
        "X" => make(CellKind::NotX, 1, "X", Some(ICON_PLUS), None, None, None),
        "H" => make(CellKind::Standard, 1, "H", Some(ICON_H), None, None, None),
        "Y" => make(CellKind::Standard, 1, "Y", Some(ICON_Y), None, None, None),
        "Z" => make(CellKind::Standard, 1, "Z", Some(ICON_Z), None, None, None),
        "X^½" => make(
            CellKind::Standard,
            1,
            "√X",
            Some(ICON_SQRTX),
            None,
            None,
            None,
        ),
        "X^-½" => make(
            CellKind::Standard,
            1,
            "√X†",
            Some(ICON_SQRTXDAGGER),
            None,
            None,
            None,
        ),
        "Y^½" => make(
            CellKind::Standard,
            1,
            "√Y",
            Some(ICON_SQRTY),
            None,
            None,
            None,
        ),
        "Y^-½" => make(
            CellKind::Standard,
            1,
            "√Y†",
            Some(ICON_SQRTYDAGGER),
            None,
            None,
            None,
        ),
        "X^¼" => make(
            CellKind::Standard,
            1,
            "X^¼",
            Some(ICON_QUARTERX),
            None,
            None,
            None,
        ),
        "X^-¼" => make(
            CellKind::Standard,
            1,
            "X^-¼",
            Some(ICON_QUARTERXDAGGER),
            None,
            None,
            None,
        ),
        "Y^¼" => make(
            CellKind::Standard,
            1,
            "Y^¼",
            Some(ICON_QUARTERY),
            None,
            None,
            None,
        ),
        "Y^-¼" => make(
            CellKind::Standard,
            1,
            "Y^-¼",
            Some(ICON_QUARTERYDAGGER),
            None,
            None,
            None,
        ),
        "S" | "Z^½" => make(CellKind::Standard, 1, "S", Some(ICON_S), None, None, None),
        "S†" | "Z^-½" => make(
            CellKind::Standard,
            1,
            "S†",
            Some(ICON_SDAGGER),
            None,
            None,
            None,
        ),
        "T" | "Z^¼" => make(CellKind::Standard, 1, "T", Some(ICON_T), None, None, None),
        "T†" | "Z^-¼" => make(
            CellKind::Standard,
            1,
            "T†",
            Some(ICON_TDAGGER),
            None,
            None,
            None,
        ),
        "P" => {
            let key = angle.clone().unwrap_or_else(|| "π/2".to_string());
            make(
                CellKind::Phase,
                1,
                "Φ",
                Some(ICON_P),
                angle,
                None,
                Some(key),
            )
        }
        "Rx" => make(
            CellKind::Standard,
            1,
            "Rx",
            Some(ICON_RX),
            angle,
            None,
            None,
        ),
        "Ry" => make(
            CellKind::Standard,
            1,
            "Ry",
            Some(ICON_RY),
            angle,
            None,
            None,
        ),
        "Rz" => make(
            CellKind::Standard,
            1,
            "Rz",
            Some(ICON_RZ),
            angle,
            None,
            None,
        ),
        "Rxx" | "Ryy" | "Rzz" => {
            let icon = match head {
                "Rxx" => ICON_RXX,
                "Ryy" => ICON_RYY,
                _ => ICON_RZZ,
            };
            let key = format!("{head}:{}", angle.as_deref().unwrap_or("π/2"));
            make(CellKind::Rzz, 1, head, Some(icon), angle, Some(key), None)
        }
        "|0>" => make(
            CellKind::Write0,
            1,
            "0",
            Some(ICON_DIGIT0),
            None,
            None,
            None,
        ),
        "|1>" => make(
            CellKind::Write1,
            1,
            "1",
            Some(ICON_DIGIT1),
            None,
            None,
            None,
        ),
        "|+>" | "|->" | "|i>" | "|-i>" => {
            let sym = match head {
                "|+>" => "+",
                "|->" => "−",
                "|i>" => "i",
                _ => "−i",
            };
            make(CellKind::WriteEquatorial, 1, sym, None, None, None, None)
        }
        "Measure" => make(CellKind::Measure, 1, "", None, None, None, None),
        "Bloch" => make(CellKind::Bloch, 1, "Bloch", None, None, None, None),
        "QFT" => make(
            CellKind::Standard,
            1,
            "QFT",
            Some(ICON_QFT),
            None,
            None,
            None,
        ),
        "QFT†" => make(
            CellKind::Standard,
            1,
            "QFT†",
            Some(ICON_QFTDAGGER),
            None,
            None,
            None,
        ),
        "rev" => make(
            CellKind::Standard,
            1,
            "rev",
            Some(ICON_REVERSE),
            None,
            None,
            None,
        ),
        "PhaseGradient" => make(
            CellKind::Standard,
            1,
            "PhaseGradient",
            Some(ICON_PHASEGRADIENT),
            None,
            None,
            None,
        ),
        _ => {
            if let Some((prefix, span)) = split_trailing_span(head) {
                return match prefix {
                    "Amps" | "Amp" => {
                        make(CellKind::AmpDisplay, span, "Amps", None, None, None, None)
                    }
                    "Probability" | "Chance" | "Probs" => {
                        make(CellKind::ProbDisplay, span, "Prob", None, None, None, None)
                    }
                    "Density" => make(CellKind::DensityDisplay, span, "ρ", None, None, None, None),
                    "QFT" => make(
                        CellKind::Standard,
                        span,
                        "QFT",
                        Some(ICON_QFT),
                        None,
                        None,
                        None,
                    ),
                    "QFT†" => make(
                        CellKind::Standard,
                        span,
                        "QFT†",
                        Some(ICON_QFTDAGGER),
                        None,
                        None,
                        None,
                    ),
                    "rev" => make(
                        CellKind::Standard,
                        span,
                        "rev",
                        Some(ICON_REVERSE),
                        None,
                        None,
                        None,
                    ),
                    "PhaseGradient" => make(
                        CellKind::Standard,
                        span,
                        "PhaseGradient",
                        Some(ICON_PHASEGRADIENT),
                        None,
                        None,
                        None,
                    ),
                    "inc" => make(CellKind::Standard, span, "+1", None, None, None, None),
                    "dec" => make(CellKind::Standard, span, "-1", None, None, None, None),
                    "+=A" => make(CellKind::Standard, span, "+A", None, None, None, None),
                    "-=A" => make(CellKind::Standard, span, "-A", None, None, None, None),
                    "×=A" | "*=A" => make(CellKind::Standard, span, "×A", None, None, None, None),
                    "inputA" => make(CellKind::Standard, span, "A", None, None, None, None),
                    "inputB" => make(CellKind::Standard, span, "B", None, None, None, None),
                    _ => make(CellKind::Standard, span, prefix, None, angle, None, None),
                };
            }

            match head {
                "Amps" => make(CellKind::AmpDisplay, 1, "Amps", None, None, None, None),
                "Probability" | "Chance" | "Probs" => {
                    make(CellKind::ProbDisplay, 1, "Prob", None, None, None, None)
                }
                "Density" => make(CellKind::DensityDisplay, 1, "ρ", None, None, None, None),
                "inc" => make(CellKind::Standard, 1, "+1", None, None, None, None),
                "dec" => make(CellKind::Standard, 1, "-1", None, None, None, None),
                other => make(CellKind::Standard, 1, other, None, angle, None, None),
            }
        }
    }
}

fn split_trailing_span(head: &str) -> Option<(&str, usize)> {
    let prefixes = [
        "QFT†",
        "QFT",
        "rev",
        "PhaseGradient",
        "Amps",
        "Probability",
        "Chance",
        "Probs",
        "Density",
        "inc",
        "dec",
        "+=A",
        "-=A",
        "×=A",
        "*=A",
        "inputA",
        "inputB",
    ];
    for p in prefixes {
        if let Some(rest) = head.strip_prefix(p) {
            if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(span) = rest.parse::<usize>() {
                    if span >= 1 {
                        return Some((p, span.min(32)));
                    }
                }
            }
        }
    }
    None
}

fn render_card_png(
    fontdb: &Arc<fontdb::Database>,
    raw_json: &str,
    is_default_brand: bool,
) -> Result<Vec<u8>, String> {
    let circuit = parse_circuit(raw_json)?;
    let svg = build_card_svg(&circuit, is_default_brand);

    let options = Options {
        fontdb: Arc::clone(fontdb),
        font_family: "Geist".to_string(),
        ..Options::default()
    };

    let tree = Tree::from_str(&svg, &options).map_err(|e| format!("SVG parse failed: {e}"))?;
    let mut pixmap = Pixmap::new(OGP_WIDTH, OGP_HEIGHT)
        .ok_or_else(|| "failed to allocate pixmap".to_string())?;
    resvg::render(&tree, usvg::Transform::default(), &mut pixmap.as_mut());
    pixmap
        .encode_png()
        .map_err(|e| format!("PNG encode failed: {e}"))
}

fn build_card_svg(circuit: &ParsedCircuit, is_default_brand: bool) -> String {
    let mut s = String::with_capacity(24 * 1024);
    s.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{OGP_WIDTH}" height="{OGP_HEIGHT}" viewBox="0 0 {OGP_WIDTH} {OGP_HEIGHT}">"##
    ));

    let footer_y = 486.0_f32;
    s.push_str(&format!(
        r##"<rect x="0" y="0" width="{OGP_WIDTH}" height="{footer_y}" fill="{COLOR_BG_2}" />"##
    ));

    s.push_str(&format!(
        r##"<rect x="0" y="{footer_y}" width="{OGP_WIDTH}" height="{}" fill="{COLOR_BG}" />"##,
        OGP_HEIGHT as f32 - footer_y
    ));
    s.push_str(&format!(
        r##"<line x1="0" y1="{footer_y}" x2="{OGP_WIDTH}" y2="{footer_y}" stroke="{COLOR_UI}" stroke-width="1.5" />"##
    ));

    let stage_x = 40.0_f32;
    let stage_w = 1120.0_f32;
    let mut inner_top = 34.0_f32;
    if !circuit.params.is_empty() {
        draw_param_chips(&mut s, &circuit.params, 52.0, 24.0);
        inner_top = 72.0;
    }

    let vis_wires = circuit.total_wires.min(MAX_VISIBLE_WIRES);
    let vis_cols = circuit.cols.len().min(MAX_VISIBLE_COLS);
    let hidden_wires = circuit.total_wires.saturating_sub(vis_wires);
    let hidden_cols = circuit.total_cols.saturating_sub(vis_cols);

    let has_blocks = circuit.blocks.iter().any(|b| b.start_col < vis_cols);
    let block_head_pad = if has_blocks { 30.0 } else { 0.0 };
    let bottom_badge_pad = if hidden_wires > 0 { 36.0 } else { 28.0 };
    let right_badge_pad = if hidden_cols > 0 { 120.0 } else { 32.0 };
    let left_pad = 32.0_f32;

    let avail_w = (stage_w - left_pad - right_badge_pad).max(200.0);
    let avail_h = (footer_y - inner_top - block_head_pad - bottom_badge_pad).max(120.0);

    let cols_for_scale = vis_cols.max(1) as f32;
    let wires_for_scale = vis_wires.max(1) as f32;

    let max_gate_by_w = avail_w / (cols_for_scale * 1.44);
    let max_gate_by_h = avail_h / (wires_for_scale * 1.54);
    let gate_size = max_gate_by_w.min(max_gate_by_h).clamp(28.0, 62.0);
    let col_step = (gate_size * 1.44).min(avail_w / cols_for_scale);
    let wire_step = (gate_size * 1.52).min(avail_h / wires_for_scale);
    let scale = gate_size / 40.0;

    let grid_w = if vis_cols > 0 {
        (vis_cols.saturating_sub(1) as f32) * col_step + gate_size
    } else {
        avail_w * 0.6
    };
    let grid_h = (vis_wires.saturating_sub(1) as f32) * wire_step + gate_size;

    let origin_x = stage_x + left_pad + ((avail_w - grid_w) * 0.5).max(0.0);
    let origin_y = inner_top + block_head_pad + ((avail_h - grid_h) * 0.5).max(0.0);

    let wire_x1 = (origin_x - gate_size * 0.65).max(stage_x + 8.0);
    let wire_x2 =
        (origin_x + grid_w + gate_size * 0.65).min(stage_x + stage_w - right_badge_pad + 16.0);

    for block in &circuit.blocks {
        if block.start_col >= vis_cols {
            continue;
        }
        let end_col = block.end_col.min(vis_cols - 1);
        let first_cx = origin_x + (block.start_col as f32) * col_step + gate_size * 0.5;
        let last_cx = origin_x + (end_col as f32) * col_step + gate_size * 0.5;
        let bx = first_cx - col_step * 0.5;
        let bw = (last_cx - first_cx) + col_step;
        let first_wy = origin_y + gate_size * 0.5;
        let last_wy =
            origin_y + ((vis_wires.saturating_sub(1)) as f32) * wire_step + gate_size * 0.5;
        let pad_y = wire_step * 0.5 + 8.0 * scale;
        let by = first_wy - pad_y;
        let bh = (last_wy - first_wy) + pad_y * 2.0;
        let rule_h = (2.0 * scale).clamp(2.0, 3.0);

        s.push_str(&format!(
            r##"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" fill="{COLOR_UI}" fill-opacity="0.55" />"##
        ));
        s.push_str(&format!(
            r##"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{rule_h:.1}" fill="{COLOR_BLUE_400}" />"##
        ));
        s.push_str(&format!(
            r##"<rect x="{bx:.1}" y="{:.1}" width="{bw:.1}" height="{rule_h:.1}" fill="{COLOR_BLUE_400}" />"##,
            by + bh - rule_h
        ));
        if !block.label.is_empty() {
            let label = truncate_chars(&block.label, 18);
            let font_sz = (12.0 * scale).clamp(11.0, 15.0);
            s.push_str(&format!(
                r##"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, QniJapaneseFallback, monospace" font-size="{font_sz:.1}" font-weight="600" fill="{COLOR_BLUE_400}">{}</text>"##,
                bx + bw * 0.5,
                by - 7.0,
                xml_escape(&label)
            ));
        }
    }

    let wire_stroke = (2.0 * scale).clamp(1.8, 3.0);
    for w in 0..vis_wires {
        let wy = origin_y + (w as f32) * wire_step + gate_size * 0.5;
        s.push_str(&format!(
            r##"<line x1="{wire_x1:.1}" y1="{wy:.1}" x2="{wire_x2:.1}" y2="{wy:.1}" stroke="{COLOR_UI_2}" stroke-width="{wire_stroke:.1}" />"##
        ));
    }

    let param_color_map: BTreeMap<&str, &str> = circuit
        .params
        .keys()
        .enumerate()
        .map(|(idx, name)| {
            (
                name.as_str(),
                PARAM_ACCENT_COLORS[idx % PARAM_ACCENT_COLORS.len()],
            )
        })
        .collect();

    let conn_w = (4.0 * scale).clamp(3.0, 6.0);
    for (col_idx, col) in circuit.cols.iter().take(vis_cols).enumerate() {
        let cx = origin_x + (col_idx as f32) * col_step + gate_size * 0.5;

        let has_control = col
            .iter()
            .any(|c| matches!(c.kind, CellKind::Control | CellKind::AntiControl));

        if has_control && col.len() >= 2 {
            let mut min_y = f32::MAX;
            let mut max_y = f32::MIN;
            let mut has_offscreen = false;
            for c in col {
                if !matches!(
                    c.kind,
                    CellKind::Bloch
                        | CellKind::ProbDisplay
                        | CellKind::AmpDisplay
                        | CellKind::DensityDisplay
                        | CellKind::Write0
                        | CellKind::Write1
                ) {
                    if c.wire < vis_wires {
                        let cy = origin_y + (c.wire as f32) * wire_step + gate_size * 0.5;
                        min_y = min_y.min(cy);
                        max_y = max_y.max(cy);
                    } else {
                        has_offscreen = true;
                    }
                }
            }
            if min_y < max_y {
                s.push_str(&format!(
                    r##"<rect x="{:.1}" y="{min_y:.1}" width="{conn_w:.1}" height="{:.1}" fill="{COLOR_CYAN_400}" />"##,
                    cx - conn_w * 0.5,
                    max_y - min_y
                ));
            }
            if has_offscreen && min_y < f32::MAX {
                let tail_start = max_y.max(min_y);
                let tail_end = origin_y + grid_h + 6.0;
                if tail_end > tail_start {
                    s.push_str(&format!(
                        r##"<line x1="{cx:.1}" y1="{tail_start:.1}" x2="{cx:.1}" y2="{tail_end:.1}" stroke="{COLOR_CYAN_400}" stroke-width="{conn_w:.1}" stroke-dasharray="5 5" />"##
                    ));
                }
            }
        }

        let swap_wires: Vec<usize> = col
            .iter()
            .filter(|c| c.kind == CellKind::Swap && c.wire < vis_wires)
            .map(|c| c.wire)
            .collect();
        if swap_wires.len() >= 2 {
            let min_w = *swap_wires.iter().min().unwrap();
            let max_w = *swap_wires.iter().max().unwrap();
            let y1 = origin_y + (min_w as f32) * wire_step + gate_size * 0.5;
            let y2 = origin_y + (max_w as f32) * wire_step + gate_size * 0.5;
            s.push_str(&format!(
                r##"<rect x="{:.1}" y="{y1:.1}" width="{conn_w:.1}" height="{:.1}" fill="{COLOR_CYAN_400}" />"##,
                cx - conn_w * 0.5,
                y2 - y1
            ));
        }

        let mut rzz_groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for c in col {
            if let Some(key) = c.rzz_key.as_deref() {
                if c.wire < vis_wires {
                    rzz_groups.entry(key).or_default().push(c.wire);
                }
            }
        }
        for wires in rzz_groups.values() {
            if wires.len() >= 2 {
                let min_w = *wires.iter().min().unwrap();
                let max_w = *wires.iter().max().unwrap();
                let y1 = origin_y + (min_w as f32) * wire_step + gate_size * 0.5;
                let y2 = origin_y + (max_w as f32) * wire_step + gate_size * 0.5;
                s.push_str(&format!(
                    r##"<rect x="{:.1}" y="{y1:.1}" width="{conn_w:.1}" height="{:.1}" fill="{COLOR_CYAN_400}" />"##,
                    cx - conn_w * 0.5,
                    y2 - y1
                ));
            }
        }

        let mut phase_groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for c in col {
            if let Some(key) = c.phase_key.as_deref() {
                if c.wire < vis_wires {
                    phase_groups.entry(key).or_default().push(c.wire);
                }
            }
        }
        for wires in phase_groups.values() {
            if wires.len() >= 2 {
                let min_w = *wires.iter().min().unwrap();
                let max_w = *wires.iter().max().unwrap();
                let y1 = origin_y + (min_w as f32) * wire_step + gate_size * 0.5;
                let y2 = origin_y + (max_w as f32) * wire_step + gate_size * 0.5;
                s.push_str(&format!(
                    r##"<rect x="{:.1}" y="{y1:.1}" width="{conn_w:.1}" height="{:.1}" fill="{COLOR_CYAN_400}" />"##,
                    cx - conn_w * 0.5,
                    y2 - y1
                ));
            }
        }

        for cell in col {
            if cell.wire >= vis_wires {
                continue;
            }
            let effective_span = cell.span.min(vis_wires - cell.wire);
            let gx = cx - gate_size * 0.5;
            let gy = origin_y + (cell.wire as f32) * wire_step;
            let gh = gate_size + ((effective_span.saturating_sub(1)) as f32) * wire_step;
            let cy = gy + gate_size * 0.5;

            let param_color = cell
                .sub_label
                .as_deref()
                .and_then(|k| param_color_map.get(k).copied());

            let show_sub_label = match cell.rzz_key.as_deref() {
                Some(key) => rzz_groups
                    .get(key)
                    .and_then(|ws| ws.iter().max().copied())
                    .is_none_or(|max_w| max_w == cell.wire),
                None => true,
            };

            draw_cell(
                &mut s,
                cell,
                gx,
                gy,
                gate_size,
                gh,
                cx,
                cy,
                scale,
                param_color,
                show_sub_label,
            );
        }
    }

    if hidden_wires > 0 {
        s.push_str(&format!(
            r##"<text x="52" y="{:.1}" font-family="Geist Mono, monospace" font-size="14" font-weight="600" fill="{COLOR_TX_2}">… +{hidden_wires} more qubits ({} total)</text>"##,
            footer_y - 16.0,
            circuit.total_wires
        ));
    }
    if hidden_cols > 0 {
        let bx = stage_x + stage_w - 16.0;
        let by = origin_y + grid_h * 0.5 + 5.0;
        s.push_str(&format!(
            r##"<rect x="{:.1}" y="{:.1}" width="88" height="30" rx="15" fill="{COLOR_BG}" stroke="{COLOR_UI_2}" stroke-width="1.5" />"##,
            bx - 88.0,
            by - 20.0
        ));
        s.push_str(&format!(
            r##"<text x="{:.1}" y="{by:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="13" font-weight="600" fill="{COLOR_TX_2}">+{hidden_cols} cols</text>"##,
            bx - 44.0
        ));
    }

    let footer_title = if is_default_brand {
        "Qni".to_string()
    } else {
        circuit
            .title
            .clone()
            .unwrap_or_else(|| "Quantum Circuit".to_string())
    };
    let footer_sub = if is_default_brand {
        "Quantum live-programming in your browser".to_string()
    } else {
        let q_word = if circuit.total_wires == 1 {
            "qubit"
        } else {
            "qubits"
        };
        let s_word = if circuit.total_cols == 1 {
            "step"
        } else {
            "steps"
        };
        format!(
            "{} {q_word} · {} {s_word}",
            circuit.total_wires, circuit.total_cols
        )
    };

    let title_text = truncate_chars(&footer_title, 34);
    let title_size = if title_text.chars().count() > 24 {
        30
    } else {
        36
    };
    let sub_font = if is_default_brand {
        "Geist, QniJapaneseFallback, sans-serif"
    } else {
        "Geist Mono, QniJapaneseFallback, monospace"
    };
    s.push_str(&format!(
        r##"<text x="52" y="514" font-family="{sub_font}" font-size="16" font-weight="600" fill="{COLOR_TX_2}">{}</text>"##,
        xml_escape(&footer_sub)
    ));
    s.push_str(&format!(
        r##"<text x="52" y="550" font-family="Geist, QniJapaneseFallback, sans-serif" font-size="{title_size}" font-weight="700" fill="{COLOR_TX}">{}</text>"##,
        xml_escape(&title_text)
    ));

    s.push_str(r##"<g transform="translate(954, 522) scale(0.125)">"##);
    s.push_str(r##"<circle cx="256" cy="256" r="236" fill="#FFFFFF" />"##);
    s.push_str(r##"<circle cx="256" cy="256" r="180" fill="#1CB0F6" />"##);
    s.push_str(r##"<path d="M256 256 L395 434" stroke="#4B4B4B" stroke-width="20" stroke-linecap="round" />"##);
    s.push_str(
        r##"<circle cx="256" cy="256" r="236" fill="none" stroke="#777777" stroke-width="20" />"##,
    );
    s.push_str("</g>");
    s.push_str(&format!(
        r##"<text x="1032" y="559" font-family="Geist, sans-serif" font-size="38" font-weight="700" fill="{COLOR_TX}">Qni</text>"##
    ));
    s.push_str(&format!(
        r##"<text x="1032" y="586" font-family="Geist Mono, monospace" font-size="16" fill="{COLOR_TX_2}">qniapp.net</text>"##
    ));

    s.push_str("</svg>");
    s
}

fn draw_param_chips(s: &mut String, params: &BTreeMap<String, String>, start_x: f32, y: f32) {
    let mut x = start_x;
    for (idx, (name, val)) in params.iter().take(6).enumerate() {
        let fg = PARAM_ACCENT_COLORS[idx % PARAM_ACCENT_COLORS.len()];
        let label = format!("{name} = {val}");
        let chip_w = (label.chars().count() as f32 * 9.5 + 24.0).max(74.0);
        if x + chip_w > 1140.0 {
            break;
        }
        s.push_str(&format!(
            r##"<rect x="{x:.1}" y="{y:.1}" width="{chip_w:.1}" height="28" rx="14" fill="{COLOR_BG}" stroke="{fg}" stroke-width="1.4" />"##
        ));
        s.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, QniJapaneseFallback, monospace" font-size="14" font-weight="700" fill="{fg}">{}</text>"##,
            x + chip_w * 0.5,
            y + 19.0,
            xml_escape(&label)
        ));
        x += chip_w + 10.0;
    }
}

fn draw_embedded_svg_icon(s: &mut String, icon_svg: &str, x: f32, y: f32, size: f32, color: &str) {
    let inner = strip_outer_svg_tags(icon_svg).replace("currentColor", color);
    let icon_scale = size / 48.0;
    s.push_str(&format!(
        r##"<g transform="translate({x:.2}, {y:.2}) scale({icon_scale:.5})">{inner}</g>"##
    ));
}

fn strip_outer_svg_tags(svg: &str) -> &str {
    let start = svg.find('>').map(|i| i + 1).unwrap_or(0);
    let end = svg.rfind("</svg>").unwrap_or(svg.len());
    if start <= end {
        &svg[start..end]
    } else {
        svg
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_cell(
    s: &mut String,
    cell: &ParsedCell,
    gx: f32,
    gy: f32,
    gw: f32,
    gh: f32,
    cx: f32,
    cy: f32,
    scale: f32,
    param_color: Option<&str>,
    show_sub_label: bool,
) {
    let rx = (6.0 * scale).clamp(4.0, 9.0);
    let icon_scale = gw / 48.0;

    match cell.kind {
        CellKind::Control => {
            let r = 8.0 * icon_scale;
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_CYAN_400}" />"##
            ));
            if !cell.label.is_empty() {
                let lx = gx + 35.5 * icon_scale;
                let ly = gy + 12.5 * icon_scale;
                let fs = 13.0 * icon_scale;
                s.push_str(&format!(
                    r##"<text x="{lx:.1}" y="{ly:.1}" text-anchor="middle" dominant-baseline="central" font-family="Geist, sans-serif" font-size="{fs:.1}" font-weight="600" fill="{COLOR_CYAN_400}">{}</text>"##,
                    xml_escape(&cell.label)
                ));
            }
        }
        CellKind::AntiControl => {
            let r = 5.0 * icon_scale;
            let sw = 3.0 * icon_scale;
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_BG_2}" stroke="{COLOR_CYAN_400}" stroke-width="{sw:.1}" />"##
            ));
            if !cell.label.is_empty() {
                let lx = gx + 35.5 * icon_scale;
                let ly = gy + 12.5 * icon_scale;
                let fs = 13.0 * icon_scale;
                s.push_str(&format!(
                    r##"<text x="{lx:.1}" y="{ly:.1}" text-anchor="middle" dominant-baseline="central" font-family="Geist, sans-serif" font-size="{fs:.1}" font-weight="600" fill="{COLOR_CYAN_400}">{}</text>"##,
                    xml_escape(&cell.label)
                ));
            }
        }
        CellKind::Swap => {
            let sw = 4.0 * icon_scale;
            let x1 = gx + 12.0 * icon_scale;
            let x2 = gx + 36.0 * icon_scale;
            let y1 = gy + 12.0 * icon_scale;
            let y2 = gy + 36.0 * icon_scale;
            s.push_str(&format!(
                r##"<line x1="{x1:.1}" y1="{y2:.1}" x2="{x2:.1}" y2="{y1:.1}" stroke="{COLOR_CYAN_400}" stroke-width="{sw:.1}" stroke-linecap="round" />"##
            ));
            s.push_str(&format!(
                r##"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{COLOR_CYAN_400}" stroke-width="{sw:.1}" stroke-linecap="round" />"##
            ));
        }
        CellKind::NotX => {
            let r = gw * 0.5;
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_CYAN_400}" />"##
            ));
            draw_embedded_svg_icon(s, ICON_PLUS, gx, gy, gw, COLOR_BG);
        }
        CellKind::Phase => {
            let r = gw * 0.5;
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_CYAN_400}" />"##
            ));
            draw_embedded_svg_icon(s, ICON_P, gx, gy, gw, COLOR_BG);
        }
        CellKind::Write0 | CellKind::Write1 => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gw:.1}" fill="{COLOR_BG_2}" />"##
            ));
            let sw = 2.0 * icon_scale;
            let bx = gx + 6.0 * icon_scale;
            let top = gy + 5.0 * icon_scale;
            let bot = gy + 43.0 * icon_scale;
            let kx = gx + 37.4516 * icon_scale;
            let tip_x = gx + 43.5 * icon_scale;
            let mid_y = gy + 24.0 * icon_scale;
            s.push_str(&format!(
                r##"<line x1="{bx:.1}" y1="{top:.1}" x2="{bx:.1}" y2="{bot:.1}" stroke="{COLOR_TX_2}" stroke-width="{sw:.1}" stroke-linecap="round" />"##
            ));
            s.push_str(&format!(
                r##"<polyline points="{kx:.1},{top:.1} {tip_x:.1},{mid_y:.1} {kx:.1},{bot:.1}" fill="none" stroke="{COLOR_TX_2}" stroke-width="{sw:.1}" stroke-linecap="round" stroke-linejoin="round" />"##
            ));
            let (icon, digit_color) = if cell.kind == CellKind::Write0 {
                (ICON_DIGIT0, COLOR_RED_600)
            } else {
                (ICON_DIGIT1, COLOR_BLUE_600)
            };
            draw_embedded_svg_icon(s, icon, gx, gy, gw, digit_color);
        }
        CellKind::WriteEquatorial => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gw:.1}" fill="{COLOR_BG_2}" />"##
            ));
            let sw = 2.0 * icon_scale;
            let bx = gx + 6.0 * icon_scale;
            let top = gy + 5.0 * icon_scale;
            let bot = gy + 43.0 * icon_scale;
            let kx = gx + 37.4516 * icon_scale;
            let tip_x = gx + 43.5 * icon_scale;
            let mid_y = gy + 24.0 * icon_scale;
            s.push_str(&format!(
                r##"<line x1="{bx:.1}" y1="{top:.1}" x2="{bx:.1}" y2="{bot:.1}" stroke="{COLOR_TX_2}" stroke-width="{sw:.1}" stroke-linecap="round" />"##
            ));
            s.push_str(&format!(
                r##"<polyline points="{kx:.1},{top:.1} {tip_x:.1},{mid_y:.1} {kx:.1},{bot:.1}" fill="none" stroke="{COLOR_TX_2}" stroke-width="{sw:.1}" stroke-linecap="round" stroke-linejoin="round" />"##
            ));
            if cell.label == "−i" {
                let minus_size = 15.0 * icon_scale;
                let i_size = 24.0 * icon_scale;
                let mx = gx + 13.0 * icon_scale;
                let my = gy + 24.0 * icon_scale + minus_size * 0.34;
                let ix = gx + 23.5 * icon_scale;
                let iy = gy + 24.0 * icon_scale + i_size * 0.34;
                s.push_str(&format!(
                    r##"<text x="{mx:.1}" y="{my:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{minus_size:.1}" font-weight="600" fill="{COLOR_PURPLE_600}">−</text>"##
                ));
                s.push_str(&format!(
                    r##"<text x="{ix:.1}" y="{iy:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{i_size:.1}" font-weight="600" fill="{COLOR_PURPLE_600}">i</text>"##
                ));
            } else {
                let label = xml_escape(&cell.label);
                let font_size = 24.0 * icon_scale;
                let tx = gx + if cell.label == "i" { 23.5 } else { 22.0 } * icon_scale;
                let ty = gy + 24.0 * icon_scale + font_size * 0.34;
                s.push_str(&format!(
                    r##"<text x="{tx:.1}" y="{ty:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font_size:.1}" font-weight="600" fill="{COLOR_PURPLE_600}">{label}</text>"##
                ));
            }
        }
        CellKind::Measure => {
            let mask_pad = 3.0 * scale;
            s.push_str(&format!(
                r##"<rect x="{:.1}" y="{gy:.1}" width="{:.1}" height="{gw:.1}" fill="{COLOR_BG_2}" />"##,
                gx - mask_pad,
                gw + mask_pad * 2.0
            ));
            let sw = 2.0 * icon_scale;
            let arc_cx = gx + 24.0 * icon_scale;
            let arc_cy = gy + 36.0 * icon_scale;
            let arc_r = 20.0 * icon_scale;
            s.push_str(&format!(
                r##"<path d="M {:.1} {arc_cy:.1} A {arc_r:.1} {arc_r:.1} 0 0 1 {:.1} {arc_cy:.1}" fill="none" stroke="{COLOR_PURPLE_600}" stroke-width="{sw:.1}" stroke-linecap="round" />"##,
                arc_cx - arc_r,
                arc_cx + arc_r
            ));
            let px = gx + 24.625 * icon_scale;
            let py = gy + 33.5 * icon_scale;
            let nx = gx + 37.75 * icon_scale;
            let ny = gy + 11.0 * icon_scale;
            let pr = 3.5 * icon_scale;
            s.push_str(&format!(
                r##"<line x1="{px:.1}" y1="{py:.1}" x2="{nx:.1}" y2="{ny:.1}" stroke="{COLOR_PURPLE_600}" stroke-width="{sw:.1}" stroke-linecap="round" />"##
            ));
            s.push_str(&format!(
                r##"<circle cx="{px:.1}" cy="{py:.1}" r="{pr:.1}" fill="{COLOR_PURPLE_600}" />"##
            ));
        }
        CellKind::Bloch => {
            let r = gw * 0.5 - 1.0;
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_BG_2}" stroke="{COLOR_TX_3}" stroke-width="1.5" />"##
            ));
            let thin = r * 0.36;
            let diag = r * 0.30;
            s.push_str(&format!(
                r##"<line x1="{:.1}" y1="{cy:.1}" x2="{:.1}" y2="{cy:.1}" stroke="{COLOR_TX_3}" stroke-width="1" />"##,
                cx - r,
                cx + r
            ));
            s.push_str(&format!(
                r##"<line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{:.1}" stroke="{COLOR_TX_3}" stroke-width="1" />"##,
                cy - r,
                cy + r
            ));
            s.push_str(&format!(
                r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{COLOR_TX_3}" stroke-width="1" />"##,
                cx - diag,
                cy + diag,
                cx + diag,
                cy - diag
            ));
            s.push_str(&format!(
                r##"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{thin:.1}" ry="{r:.1}" fill="none" stroke="{COLOR_TX_3}" stroke-width="1" />"##
            ));
            s.push_str(&format!(
                r##"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{r:.1}" ry="{thin:.1}" fill="none" stroke="{COLOR_TX_3}" stroke-width="1" />"##
            ));
            let dot_r = (4.0 * scale).clamp(3.0, 5.0);
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{dot_r:.1}" fill="{COLOR_TX_3}" stroke="{COLOR_TX}" stroke-width="1" />"##
            ));
        }
        CellKind::ProbDisplay => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" rx="{rx:.1}" fill="{COLOR_BG}" stroke="{COLOR_UI_2}" stroke-width="1.4" />"##
            ));
            let bars = [0.30_f32, 0.75, 0.55, 0.20];
            let pad = gw * 0.16;
            let bar_area_h = gh - pad * 2.0;
            let bar_h = (bar_area_h / bars.len() as f32) * 0.65;
            let step = bar_area_h / bars.len() as f32;
            for (i, w_frac) in bars.iter().enumerate() {
                let by = gy + pad + (i as f32) * step + (step - bar_h) * 0.5;
                let bw = (gw - pad * 2.0) * *w_frac;
                s.push_str(&format!(
                    r##"<rect x="{:.1}" y="{by:.1}" width="{bw:.1}" height="{bar_h:.1}" rx="2" fill="{COLOR_BLUE_200}" stroke="{COLOR_BLUE_400}" stroke-width="0.8" />"##,
                    gx + pad
                ));
            }
        }
        CellKind::AmpDisplay => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" rx="{rx:.1}" fill="{COLOR_BG}" stroke="{COLOR_UI_2}" stroke-width="1.4" />"##
            ));
            let r = (gw * 0.26).clamp(6.0, 15.0);
            let mid_y = gy + gh * 0.5;
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{mid_y:.1}" r="{r:.1}" fill="{COLOR_BLUE_200}" stroke="{COLOR_BLUE_400}" stroke-width="1.2" />"##
            ));
            s.push_str(&format!(
                r##"<line x1="{cx:.1}" y1="{mid_y:.1}" x2="{cx:.1}" y2="{:.1}" stroke="{COLOR_TX}" stroke-width="1.6" stroke-linecap="round" />"##,
                mid_y - r
            ));
        }
        CellKind::DensityDisplay => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" rx="{rx:.1}" fill="{COLOR_BG}" stroke="{COLOR_UI_2}" stroke-width="1.4" />"##
            ));
            let font = (gw * 0.36).clamp(12.0, 20.0);
            let mid_y = gy + gh * 0.5;
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist, sans-serif" font-size="{font:.1}" font-weight="700" fill="{COLOR_BLUE_600}">ρ</text>"##,
                mid_y + font * 0.35
            ));
        }
        CellKind::PostSelect => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gw:.1}" fill="{COLOR_BG_2}" />"##
            ));
            let sw = 2.0 * icon_scale;
            let y1 = gy + 8.0 * icon_scale;
            let y2 = gy + 40.0 * icon_scale;
            for bx in [gx + 4.0 * icon_scale, gx + 44.0 * icon_scale] {
                s.push_str(&format!(
                    r##"<line x1="{bx:.1}" y1="{y1:.1}" x2="{bx:.1}" y2="{y2:.1}" stroke="{COLOR_TX_2}" stroke-width="{sw:.1}" stroke-linecap="round" />"##
                ));
            }
            let sym_color = match cell.label.as_str() {
                "0" => COLOR_RED_600,
                "1" => COLOR_BLUE_600,
                _ => COLOR_PURPLE_600,
            };
            let font = (gw * 0.42).clamp(12.0, 22.0);
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font:.1}" font-weight="700" fill="{sym_color}">{}</text>"##,
                cy + font * 0.36,
                xml_escape(&cell.label)
            ));
        }
        CellKind::Standard | CellKind::Rzz => {
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" rx="{rx:.1}" fill="{COLOR_CYAN_400}" />"##
            ));
            let icon_y = gy + (gh - gw) * 0.5;
            if let Some(svg) = cell.icon_svg {
                draw_embedded_svg_icon(s, svg, gx, icon_y, gw, COLOR_BG);
            } else {
                let chars = cell.label.chars().count();
                let font = match chars {
                    0..=2 => (gw * 0.42).clamp(12.0, 24.0),
                    3 => (gw * 0.30).clamp(10.0, 18.0),
                    _ => (gw * 0.24).clamp(9.0, 14.0),
                };
                let mid_y = gy + gh * 0.5;
                s.push_str(&format!(
                    r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist, QniJapaneseFallback, sans-serif" font-size="{font:.1}" font-weight="700" fill="{COLOR_BG}">{}</text>"##,
                    mid_y + font * 0.36,
                    xml_escape(&cell.label)
                ));
            }
        }
    }

    let mut sub_offset = 0.0_f32;
    if show_sub_label {
        if let Some(angle) = cell.sub_label.as_deref() {
            let color = param_color.unwrap_or(COLOR_TX);
            let font = (gw * 0.28).clamp(10.5, 14.5);
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, QniJapaneseFallback, monospace" font-size="{font:.1}" font-weight="700" fill="{color}">{}</text>"##,
                gy + gh + font + 2.0,
                xml_escape(&truncate_chars(angle, 10))
            ));
            sub_offset = font + 3.0;
        }
    }

    if let Some(flag) = cell.flag.as_deref() {
        let font = (gw * 0.24).clamp(9.5, 13.0);
        let text = if cell.is_write_flag {
            truncate_chars(flag, 10)
        } else {
            format!("if {}", truncate_chars(flag, 10))
        };
        s.push_str(&format!(
            r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font:.1}" font-weight="600" fill="{COLOR_TX}">{}</text>"##,
            gy + gh + font + 2.0 + sub_offset,
            xml_escape(&text)
        ));
    }
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let taken: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{taken}…")
    } else {
        taken
    }
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_probability_displays() {
        let cells = [
            "Probability",
            "Probability4",
            "Chance",
            "Chance4",
            "Probs",
            "Probs4",
        ]
        .map(|token| {
            let cell = parse_token(token, 0);
            (cell.kind, cell.span, cell.label)
        });
        assert_eq!(
            cells,
            [1, 4, 1, 4, 1, 4].map(|span| (CellKind::ProbDisplay, span, "Prob".to_string()))
        );
    }

    #[test]
    fn recognizes_unicode_projectors() {
        let cells = ["|0⟩⟨0|", "|1⟩⟨1|", "|+⟩⟨+|", "|-⟩⟨-|", "|i⟩⟨i|", "|-i⟩⟨-i|"].map(|token| {
            let cell = parse_token(token, 0);
            (cell.kind, cell.label, cell.flag)
        });
        assert_eq!(
            cells,
            ["0", "1", "+", "−", "i", "−i"].map(|label| (
                CellKind::PostSelect,
                label.to_string(),
                None
            ))
        );
    }

    #[test]
    fn recognizes_ascii_projectors_without_a_flag() {
        let cells = [
            "|0><0|", "|1><1|", "|+><+|", "|-><-|", "|i><i|", "|-i><-i|", "|X><X|", "|/><|",
        ]
        .map(|token| {
            let cell = parse_token(token, 0);
            (cell.kind, cell.label, cell.flag)
        });
        assert_eq!(
            cells,
            ["0", "1", "+", "−", "i", "−i", "i", "−i"].map(|label| (
                CellKind::PostSelect,
                label.to_string(),
                None
            ))
        );
    }

    #[test]
    fn preserves_conditional_flag_parsing() {
        let cell = parse_token("X<ready", 0);
        assert_eq!(
            (cell.kind, cell.flag, cell.is_write_flag),
            (CellKind::NotX, Some("ready".to_string()), false)
        );
    }

    #[test]
    fn renders_default_brand_png() {
        let renderer = OgpRenderer::new(Path::new("/nonexistent")).expect("renderer");
        let png = renderer.default_png();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(png.len() > 2000);
    }

    #[test]
    fn renders_qaoa_and_japanese_title_png_with_cache() {
        let renderer = OgpRenderer::new(Path::new("/nonexistent")).expect("renderer");
        let json = r#"{"title":"QAOA 4量子ビット Max-Cut","params":{"γ":"π/4","β":"π/8"},"cols":[["{初期化"],["H","H","H","H"],["}"],["{コスト層"],["Rzz(γ)","Rzz(γ)",1,1],[1,"Rzz(γ)","Rzz(γ)",1],["}"],["{ミキサー"],["Rx(β)","Rx(β)","Rx(β)","Rx(β)"],["}"]]}"#;
        let first = renderer.render_circuit_png(json).expect("first render");
        let second = renderer.render_circuit_png(json).expect("cached render");
        assert!(first.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn truncates_large_32_qubit_circuit_cleanly() {
        let renderer = OgpRenderer::new(Path::new("/nonexistent")).expect("renderer");
        let mut col = vec![Value::from(1); 32];
        col[0] = Value::from("•");
        col[31] = Value::from("X");
        let json = serde_json::json!({
            "title": "32-qubit GHZ",
            "cols": [["H"], col]
        })
        .to_string();
        let png = renderer.render_circuit_png(&json).expect("32q render");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn renders_equatorial_write_gates_with_purple_labels() {
        let renderer = OgpRenderer::new(Path::new("/nonexistent")).expect("renderer");
        let json = r#"{"title":"Equatorial States","cols":[["|+>","|->","|i>","|-i>"]]}"#;
        let parsed = parse_circuit(json).expect("parsed");
        let svg = build_card_svg(&parsed, false);
        assert!(svg.contains(COLOR_PURPLE_600));
        assert!(svg.contains(">−<"));
        assert!(svg.contains(">i<"));
        let png = renderer.render_circuit_png(json).expect("equatorial png");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn rejects_invalid_or_oversized_json() {
        let renderer = OgpRenderer::new(Path::new("/nonexistent")).expect("renderer");
        assert!(renderer.render_circuit_png("not-json").is_err());
        let huge = "a".repeat(MAX_CIRCUIT_JSON_BYTES + 1);
        assert!(renderer.render_circuit_png(&huge).is_err());
    }
}
