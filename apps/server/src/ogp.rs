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

// Flexoki Light palette (matching apps/web/src/colors/flexoki.rs)
const COLOR_BG: &str = "#FFFCF0";
const COLOR_BG_2: &str = "#F2F0E5";
const COLOR_UI: &str = "#E6E4D9";
const COLOR_UI_2: &str = "#DAD8CE";
const COLOR_TX_3: &str = "#B7B5AC";
const COLOR_TX_2: &str = "#6F6E69";
const COLOR_TX: &str = "#100F0F";
const COLOR_BLUE: &str = "#205EA6";
const COLOR_BLUE_BG: &str = "#EDF4F9";
const COLOR_CYAN: &str = "#24837B";
const COLOR_CYAN_BG: &str = "#EAF5F4";
const COLOR_ORANGE: &str = "#BC5215";
const COLOR_ORANGE_BG: &str = "#FBF1EA";
const COLOR_PURPLE: &str = "#5E409D";
const COLOR_PURPLE_BG: &str = "#F3EFFA";

const PARAM_COLORS: [(&str, &str); 4] = [
    (COLOR_BLUE, COLOR_BLUE_BG),
    (COLOR_ORANGE, COLOR_ORANGE_BG),
    (COLOR_CYAN, COLOR_CYAN_BG),
    (COLOR_PURPLE, COLOR_PURPLE_BG),
];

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
    sub_label: Option<String>,
    flag: Option<String>,
    is_param_angle: bool,
    rzz_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellKind {
    Control,
    AntiControl,
    Swap,
    NotX,
    Write,
    Measure,
    Rzz,
    Display,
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
                params.insert(k.clone(), s.to_string());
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
            let cell = parse_token(tok, wire, &params);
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

fn parse_token(token: &str, wire: usize, params: &BTreeMap<String, String>) -> ParsedCell {
    // Split classical flag (`>` for measure write, `<` for conditional)
    let (base_tok, flag) = if let Some((left, right)) = token.split_once('<') {
        (left, Some(right.to_string()))
    } else if let Some((left, right)) = token.split_once('>') {
        if left.starts_with("Measure") {
            (left, Some(right.to_string()))
        } else {
            (token, None)
        }
    } else {
        (token, None)
    };

    // Split optional angle in parentheses: `Rx(π/2)`, `Rzz(γ)`, `P(π/4)`
    let (head, angle) = if let Some(idx) = base_tok.find('(') {
        if base_tok.ends_with(')') && idx + 1 < base_tok.len() {
            (
                &base_tok[..idx],
                Some(base_tok[idx + 1..base_tok.len() - 1].to_string()),
            )
        } else {
            (base_tok, None)
        }
    } else {
        (base_tok, None)
    };

    let is_param_angle = angle.as_deref().is_some_and(|a| params.contains_key(a));

    match head {
        "•" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::Control,
            label: String::new(),
            sub_label: None,
            flag,
            is_param_angle: false,
            rzz_key: None,
        },
        "◦" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::AntiControl,
            label: String::new(),
            sub_label: None,
            flag,
            is_param_angle: false,
            rzz_key: None,
        },
        "Swap" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::Swap,
            label: String::new(),
            sub_label: None,
            flag,
            is_param_angle: false,
            rzz_key: None,
        },
        "X" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::NotX,
            label: "X".to_string(),
            sub_label: None,
            flag,
            is_param_angle: false,
            rzz_key: None,
        },
        "|0>" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::Write,
            label: "|0>".to_string(),
            sub_label: None,
            flag: None,
            is_param_angle: false,
            rzz_key: None,
        },
        "|1>" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::Write,
            label: "|1>".to_string(),
            sub_label: None,
            flag: None,
            is_param_angle: false,
            rzz_key: None,
        },
        "Measure" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::Measure,
            label: String::new(),
            sub_label: None,
            flag,
            is_param_angle: false,
            rzz_key: None,
        },
        "Rzz" => {
            let key = angle.clone().unwrap_or_else(|| "π/2".to_string());
            ParsedCell {
                wire,
                span: 1,
                kind: CellKind::Rzz,
                label: "ZZ".to_string(),
                sub_label: angle,
                flag,
                is_param_angle,
                rzz_key: Some(key),
            }
        }
        "Bloch" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::Display,
            label: "Bloch".to_string(),
            sub_label: None,
            flag: None,
            is_param_angle: false,
            rzz_key: None,
        },
        "|0><0|" | "|1><1|" | "|+><+|" | "|-><-|" | "|i><i|" | "|-i><-i|" => ParsedCell {
            wire,
            span: 1,
            kind: CellKind::PostSelect,
            label: head.to_string(),
            sub_label: None,
            flag: None,
            is_param_angle: false,
            rzz_key: None,
        },
        _ => {
            if let Some((prefix, span)) = split_trailing_span(head) {
                let (kind, label) = match prefix {
                    "Amps" | "Amp" => (CellKind::Display, "Amps".to_string()),
                    "Chance" | "Probs" => (CellKind::Display, "Prob".to_string()),
                    "Density" => (CellKind::Display, "ρ".to_string()),
                    "QFT" => (CellKind::Standard, "QFT".to_string()),
                    "QFT†" => (CellKind::Standard, "QFT†".to_string()),
                    "inc" => (CellKind::Standard, "+1".to_string()),
                    "dec" => (CellKind::Standard, "-1".to_string()),
                    "+=A" => (CellKind::Standard, "+A".to_string()),
                    "-=A" => (CellKind::Standard, "-A".to_string()),
                    "×=A" | "*=A" => (CellKind::Standard, "×A".to_string()),
                    "inputA" => (CellKind::Standard, "A".to_string()),
                    "inputB" => (CellKind::Standard, "B".to_string()),
                    _ => (CellKind::Standard, prefix.to_string()),
                };
                return ParsedCell {
                    wire,
                    span,
                    kind,
                    label,
                    sub_label: angle,
                    flag,
                    is_param_angle,
                    rzz_key: None,
                };
            }

            let display_label = match head {
                "Amps" => "Amps",
                "Chance" | "Probs" => "Prob",
                "Density" => "ρ",
                "X^½" => "√X",
                "X^-½" => "√X†",
                "Y^½" => "√Y",
                "Z^½" => "S",
                "Z^-½" => "S†",
                "Z^¼" => "T",
                "Z^-¼" => "T†",
                other => other,
            };
            let kind = if matches!(head, "Amps" | "Chance" | "Probs" | "Density") {
                CellKind::Display
            } else {
                CellKind::Standard
            };
            ParsedCell {
                wire,
                span: 1,
                kind,
                label: display_label.to_string(),
                sub_label: angle,
                flag,
                is_param_angle,
                rzz_key: None,
            }
        }
    }
}

fn split_trailing_span(head: &str) -> Option<(&str, usize)> {
    let prefixes = [
        "QFT†", "QFT", "Amps", "Chance", "Probs", "Density", "inc", "dec", "+=A", "-=A", "×=A",
        "*=A", "inputA", "inputB",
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
    let mut s = String::with_capacity(16 * 1024);
    s.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{OGP_WIDTH}" height="{OGP_HEIGHT}" viewBox="0 0 {OGP_WIDTH} {OGP_HEIGHT}">"##
    ));

    // Background (Flexoki Paper)
    s.push_str(&format!(
        r##"<rect x="0" y="0" width="{OGP_WIDTH}" height="{OGP_HEIGHT}" fill="{COLOR_BG}" />"##
    ));

    // Top subtle accent bar
    s.push_str(&format!(
        r##"<rect x="0" y="0" width="{OGP_WIDTH}" height="6" fill="{COLOR_BLUE}" />"##
    ));

    // Circuit stage card
    let stage_x = 48.0_f32;
    let stage_y = 38.0_f32;
    let stage_w = 1104.0_f32;
    let stage_h = 434.0_f32;
    s.push_str(&format!(
        r##"<rect x="{stage_x}" y="{stage_y}" width="{stage_w}" height="{stage_h}" rx="18" fill="{COLOR_BG_2}" stroke="{COLOR_UI}" stroke-width="1.5" />"##
    ));

    // Optional shared parameter strip inside top of stage
    let mut inner_top = stage_y + 24.0;
    if !circuit.params.is_empty() {
        draw_param_chips(&mut s, &circuit.params, stage_x + 28.0, stage_y + 18.0);
        inner_top = stage_y + 62.0;
    }

    // Circuit geometry inside stage
    let vis_wires = circuit.total_wires.min(MAX_VISIBLE_WIRES);
    let vis_cols = circuit.cols.len().min(MAX_VISIBLE_COLS);
    let hidden_wires = circuit.total_wires.saturating_sub(vis_wires);
    let hidden_cols = circuit.total_cols.saturating_sub(vis_cols);

    let has_blocks = circuit.blocks.iter().any(|b| b.start_col < vis_cols);
    let block_head_pad = if has_blocks { 28.0 } else { 0.0 };
    let bottom_badge_pad = if hidden_wires > 0 { 30.0 } else { 18.0 };
    let right_badge_pad = if hidden_cols > 0 { 116.0 } else { 32.0 };
    let left_label_pad = 64.0_f32;

    let avail_w = (stage_w - left_label_pad - right_badge_pad - 24.0).max(200.0);
    let avail_h = (stage_y + stage_h - inner_top - block_head_pad - bottom_badge_pad).max(120.0);

    let cols_for_scale = vis_cols.max(1) as f32;
    let wires_for_scale = vis_wires.max(1) as f32;

    let max_gate_by_w = avail_w / (cols_for_scale * 1.48);
    let max_gate_by_h = avail_h / (wires_for_scale * 1.46);
    let gate_size = max_gate_by_w.min(max_gate_by_h).clamp(28.0, 62.0);
    let col_step = (gate_size * 1.46).min(avail_w / cols_for_scale);
    let wire_step = (gate_size * 1.44).min(avail_h / wires_for_scale);

    let grid_w = if vis_cols > 0 {
        (vis_cols.saturating_sub(1) as f32) * col_step + gate_size
    } else {
        avail_w * 0.6
    };
    let grid_h = (vis_wires.saturating_sub(1) as f32) * wire_step + gate_size;

    let origin_x = stage_x + left_label_pad + ((avail_w - grid_w) * 0.5).max(0.0);
    let origin_y = inner_top + block_head_pad + ((avail_h - grid_h) * 0.5).max(0.0);

    let wire_x1 = (origin_x - 24.0).max(stage_x + left_label_pad - 14.0);
    let wire_x2 = (origin_x + grid_w + 24.0).min(stage_x + stage_w - right_badge_pad + 12.0);

    // 1. Circuit blocks (behind wires)
    for block in &circuit.blocks {
        if block.start_col >= vis_cols {
            continue;
        }
        let end_col = block.end_col.min(vis_cols - 1);
        let bottom_has_sub = circuit.cols[block.start_col..=end_col].iter().any(|col| {
            col.iter().any(|c| {
                c.wire + c.span >= vis_wires && (c.sub_label.is_some() || c.flag.is_some())
            })
        });
        let bx = origin_x + (block.start_col as f32) * col_step - 10.0;
        let bw = ((end_col - block.start_col) as f32) * col_step + gate_size + 20.0;
        let by = origin_y - 10.0;
        let bh = grid_h + 20.0 + if bottom_has_sub { 14.0 } else { 0.0 };
        s.push_str(&format!(
            r##"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" rx="10" fill="{COLOR_BG}" fill-opacity="0.55" stroke="{COLOR_UI_2}" stroke-width="1.5" stroke-dasharray="5 4" />"##
        ));
        if !block.label.is_empty() {
            let label = truncate_chars(&block.label, 18);
            s.push_str(&format!(
                r##"<text x="{:.1}" y="{:.1}" font-family="Geist, QniJapaneseFallback, sans-serif" font-size="13" font-weight="700" fill="{COLOR_TX_2}">{}</text>"##,
                bx + 8.0,
                by - 6.0,
                xml_escape(&label)
            ));
        }
    }

    // 2. Qubit wires & labels
    let wire_label_size = (gate_size * 0.30).clamp(11.0, 15.0);
    for w in 0..vis_wires {
        let wy = origin_y + (w as f32) * wire_step + gate_size * 0.5;
        s.push_str(&format!(
            r##"<line x1="{wire_x1:.1}" y1="{wy:.1}" x2="{wire_x2:.1}" y2="{wy:.1}" stroke="{COLOR_TX_3}" stroke-width="2" stroke-linecap="round" />"##
        ));
        s.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="Geist Mono, monospace" font-size="{wire_label_size:.1}" fill="{COLOR_TX_2}">q{w}</text>"##,
            wire_x1 - 10.0,
            wy + wire_label_size * 0.35
        ));
    }

    // Parameter color lookup
    let param_color_map: BTreeMap<&str, (&str, &str)> = circuit
        .params
        .keys()
        .enumerate()
        .map(|(idx, name)| (name.as_str(), PARAM_COLORS[idx % PARAM_COLORS.len()]))
        .collect();

    // 3. Connectors & gates per visible column
    for (col_idx, col) in circuit.cols.iter().take(vis_cols).enumerate() {
        let cx = origin_x + (col_idx as f32) * col_step + gate_size * 0.5;

        let has_control = col
            .iter()
            .any(|c| matches!(c.kind, CellKind::Control | CellKind::AntiControl));

        // Vertical connector for controls / targets (including off-screen targets)
        if has_control && col.len() >= 2 {
            let mut min_y = f32::MAX;
            let mut max_y = f32::MIN;
            let mut has_offscreen_partner = false;
            for c in col {
                if !matches!(c.kind, CellKind::Display | CellKind::Write) {
                    if c.wire < vis_wires {
                        let cy = origin_y + (c.wire as f32) * wire_step + gate_size * 0.5;
                        min_y = min_y.min(cy);
                        max_y = max_y.max(cy);
                    } else {
                        has_offscreen_partner = true;
                    }
                }
            }
            if min_y < max_y {
                s.push_str(&format!(
                    r##"<line x1="{cx:.1}" y1="{min_y:.1}" x2="{cx:.1}" y2="{max_y:.1}" stroke="{COLOR_TX}" stroke-width="2.2" />"##
                ));
            }
            if has_offscreen_partner && min_y < f32::MAX {
                let tail_start = max_y.max(min_y);
                let tail_end = origin_y + grid_h + 6.0;
                if tail_end > tail_start {
                    s.push_str(&format!(
                        r##"<line x1="{cx:.1}" y1="{tail_start:.1}" x2="{cx:.1}" y2="{tail_end:.1}" stroke="{COLOR_TX}" stroke-width="2" stroke-dasharray="4 4" />"##
                    ));
                }
            }
        }

        // Vertical connector for Swap pairs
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
                r##"<line x1="{cx:.1}" y1="{y1:.1}" x2="{cx:.1}" y2="{y2:.1}" stroke="{COLOR_TX}" stroke-width="2.2" />"##
            ));
        }

        // Vertical connector for Rzz groups
        let mut rzz_groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for c in col {
            if let Some(key) = c.rzz_key.as_deref() {
                if c.wire < vis_wires {
                    rzz_groups.entry(key).or_default().push(c.wire);
                }
            }
        }
        for (key, wires) in &rzz_groups {
            if wires.len() >= 2 {
                let min_w = *wires.iter().min().unwrap();
                let max_w = *wires.iter().max().unwrap();
                let y1 = origin_y + (min_w as f32) * wire_step + gate_size * 0.5;
                let y2 = origin_y + (max_w as f32) * wire_step + gate_size * 0.5;
                let stroke = param_color_map
                    .get(key)
                    .map(|(fg, _)| *fg)
                    .unwrap_or(COLOR_BLUE);
                s.push_str(&format!(
                    r##"<line x1="{cx:.1}" y1="{y1:.1}" x2="{cx:.1}" y2="{y2:.1}" stroke="{stroke}" stroke-width="2.6" />"##
                ));
            }
        }

        // Draw each gate in column
        for cell in col {
            if cell.wire >= vis_wires {
                continue;
            }
            let effective_span = cell.span.min(vis_wires - cell.wire);
            let gx = cx - gate_size * 0.5;
            let gy = origin_y + (cell.wire as f32) * wire_step;
            let gh = gate_size + ((effective_span.saturating_sub(1)) as f32) * wire_step;
            let cy = gy + gate_size * 0.5;

            let param_style = cell
                .sub_label
                .as_deref()
                .and_then(|k| param_color_map.get(k).copied());

            // For Rzz pairs/groups, only show the angle label on the bottom-most visible box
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
                has_control,
                param_style,
                show_sub_label,
            );
        }
    }

    // Truncation badges if circuit is larger than visible window
    if hidden_wires > 0 {
        let bx = stage_x + 28.0;
        let by = stage_y + stage_h - 14.0;
        s.push_str(&format!(
            r##"<text x="{bx:.1}" y="{by:.1}" font-family="Geist Mono, monospace" font-size="14" font-weight="600" fill="{COLOR_TX_2}">… +{hidden_wires} more qubits ({} total)</text>"##,
            circuit.total_wires
        ));
    }
    if hidden_cols > 0 {
        let bx = stage_x + stage_w - 24.0;
        let by = origin_y + grid_h * 0.5 + 5.0;
        s.push_str(&format!(
            r##"<rect x="{:.1}" y="{:.1}" width="84" height="30" rx="15" fill="{COLOR_BG}" stroke="{COLOR_UI_2}" stroke-width="1.5" />"##,
            bx - 84.0,
            by - 20.0
        ));
        s.push_str(&format!(
            r##"<text x="{:.1}" y="{by:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="13" font-weight="600" fill="{COLOR_TX_2}">+{hidden_cols} cols</text>"##,
            bx - 42.0
        ));
    }

    // Footer: title (left) + Qni brand (right)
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
        32
    } else {
        40
    };
    s.push_str(&format!(
        r##"<text x="52" y="544" font-family="Geist, QniJapaneseFallback, sans-serif" font-size="{title_size}" font-weight="700" fill="{COLOR_TX}">{}</text>"##,
        xml_escape(&title_text)
    ));
    s.push_str(&format!(
        r##"<text x="52" y="582" font-family="Geist, QniJapaneseFallback, sans-serif" font-size="21" fill="{COLOR_TX_2}">{}</text>"##,
        xml_escape(&footer_sub)
    ));

    // Right brand badge: Qni icon (scaled from apps/web/icon.svg) + "Qni" + "qniapp.net"
    s.push_str(r##"<g transform="translate(954, 514) scale(0.125)">"##);
    s.push_str(r##"<circle cx="256" cy="256" r="236" fill="#FFFCF0" stroke="#6F6E69" stroke-width="22" />"##);
    s.push_str(r##"<circle cx="256" cy="256" r="176" fill="#205EA6" />"##);
    s.push_str(r##"<path d="M256 256 L395 434" stroke="#100F0F" stroke-width="24" stroke-linecap="round" />"##);
    s.push_str("</g>");
    s.push_str(&format!(
        r##"<text x="1032" y="551" font-family="Geist, sans-serif" font-size="38" font-weight="700" fill="{COLOR_TX}">Qni</text>"##
    ));
    s.push_str(&format!(
        r##"<text x="1032" y="578" font-family="Geist Mono, monospace" font-size="16" fill="{COLOR_TX_2}">qniapp.net</text>"##
    ));

    s.push_str("</svg>");
    s
}

fn draw_param_chips(s: &mut String, params: &BTreeMap<String, String>, start_x: f32, y: f32) {
    let mut x = start_x;
    for (idx, (name, val)) in params.iter().take(6).enumerate() {
        let (fg, bg) = PARAM_COLORS[idx % PARAM_COLORS.len()];
        let label = format!("{name} = {val}");
        let chip_w = (label.chars().count() as f32 * 9.5 + 24.0).max(72.0);
        if x + chip_w > 1120.0 {
            break;
        }
        s.push_str(&format!(
            r##"<rect x="{x:.1}" y="{y:.1}" width="{chip_w:.1}" height="28" rx="14" fill="{bg}" stroke="{fg}" stroke-width="1.3" />"##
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
    col_has_control: bool,
    param_style: Option<(&str, &str)>,
    show_sub_label: bool,
) {
    match cell.kind {
        CellKind::Control => {
            let r = (gw * 0.16).clamp(5.0, 9.5);
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_TX}" />"##
            ));
        }
        CellKind::AntiControl => {
            let r = (gw * 0.16).clamp(5.0, 9.5);
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_BG}" stroke="{COLOR_TX}" stroke-width="2.2" />"##
            ));
        }
        CellKind::Swap => {
            let r = (gw * 0.18).clamp(6.0, 10.0);
            s.push_str(&format!(
                r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{COLOR_TX}" stroke-width="2.4" stroke-linecap="round" />"##,
                cx - r,
                cy - r,
                cx + r,
                cy + r
            ));
            s.push_str(&format!(
                r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{COLOR_TX}" stroke-width="2.4" stroke-linecap="round" />"##,
                cx - r,
                cy + r,
                cx + r,
                cy - r
            ));
        }
        CellKind::NotX if col_has_control && cell.flag.is_none() => {
            let r = (gw * 0.34).clamp(11.0, 20.0);
            s.push_str(&format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{COLOR_BG}" stroke="{COLOR_BLUE}" stroke-width="2.4" />"##
            ));
            s.push_str(&format!(
                r##"<line x1="{:.1}" y1="{cy:.1}" x2="{:.1}" y2="{cy:.1}" stroke="{COLOR_BLUE}" stroke-width="2.2" />"##,
                cx - r * 0.62,
                cx + r * 0.62
            ));
            s.push_str(&format!(
                r##"<line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{:.1}" stroke="{COLOR_BLUE}" stroke-width="2.2" />"##,
                cy - r * 0.62,
                cy + r * 0.62
            ));
        }
        CellKind::Write => {
            let rx = (gw * 0.16).clamp(4.0, 8.0);
            let font = (gw * 0.36).clamp(11.0, 20.0);
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gw:.1}" rx="{rx:.1}" fill="{COLOR_BG}" stroke="{COLOR_TX_2}" stroke-width="1.6" />"##
            ));
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font:.1}" font-weight="700" fill="{COLOR_TX}">{}</text>"##,
                cy + font * 0.36,
                xml_escape(&cell.label)
            ));
        }
        CellKind::Measure => {
            let rx = (gw * 0.16).clamp(4.0, 8.0);
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gw:.1}" rx="{rx:.1}" fill="{COLOR_CYAN_BG}" stroke="{COLOR_CYAN}" stroke-width="1.8" />"##
            ));
            let arc_r = gw * 0.27;
            let arc_y = cy + gw * 0.12;
            s.push_str(&format!(
                r##"<path d="M {:.1} {:.1} A {arc_r:.1} {arc_r:.1} 0 0 1 {:.1} {:.1}" fill="none" stroke="{COLOR_CYAN}" stroke-width="2" stroke-linecap="round" />"##,
                cx - arc_r,
                arc_y,
                cx + arc_r,
                arc_y
            ));
            s.push_str(&format!(
                r##"<line x1="{cx:.1}" y1="{arc_y:.1}" x2="{:.1}" y2="{:.1}" stroke="{COLOR_TX}" stroke-width="2" stroke-linecap="round" />"##,
                cx + arc_r * 0.68,
                arc_y - arc_r * 1.05
            ));
        }
        CellKind::Display => {
            let rx = (gw * 0.16).clamp(4.0, 8.0);
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" rx="{rx:.1}" fill="{COLOR_BG}" stroke="{COLOR_PURPLE}" stroke-width="1.7" />"##
            ));
            if cell.label == "Bloch" {
                let r = (gw * 0.28).clamp(8.0, 16.0);
                let bcy = gy + gh * 0.5;
                s.push_str(&format!(
                    r##"<circle cx="{cx:.1}" cy="{bcy:.1}" r="{r:.1}" fill="{COLOR_PURPLE_BG}" stroke="{COLOR_PURPLE}" stroke-width="1.6" />"##
                ));
                s.push_str(&format!(
                    r##"<ellipse cx="{cx:.1}" cy="{bcy:.1}" rx="{r:.1}" ry="{:.1}" fill="none" stroke="{COLOR_PURPLE}" stroke-width="1" stroke-dasharray="2 2" />"##,
                    r * 0.36
                ));
                s.push_str(&format!(
                    r##"<line x1="{cx:.1}" y1="{bcy:.1}" x2="{:.1}" y2="{:.1}" stroke="{COLOR_PURPLE}" stroke-width="2" stroke-linecap="round" />"##,
                    cx + r * 0.55,
                    bcy - r * 0.55
                ));
            } else {
                let font = (gw * 0.28).clamp(10.0, 15.0);
                let mid_y = gy + gh * 0.5;
                s.push_str(&format!(
                    r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist, sans-serif" font-size="{font:.1}" font-weight="700" fill="{COLOR_PURPLE}">{}</text>"##,
                    mid_y + font * 0.35,
                    xml_escape(&cell.label)
                ));
            }
        }
        CellKind::Rzz => {
            let (fg, bg) = param_style.unwrap_or((COLOR_BLUE, COLOR_BLUE_BG));
            let r = (gw * 0.34).clamp(10.0, 20.0);
            let font = (gw * 0.28).clamp(10.0, 15.0);
            s.push_str(&format!(
                r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="6" fill="{bg}" stroke="{fg}" stroke-width="2" />"##,
                cx - r,
                cy - r,
                r * 2.0,
                r * 2.0
            ));
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist, sans-serif" font-size="{font:.1}" font-weight="700" fill="{fg}">ZZ</text>"##,
                cy + font * 0.36
            ));
        }
        CellKind::PostSelect => {
            let rx = (gw * 0.16).clamp(4.0, 8.0);
            let font = (gw * 0.24).clamp(9.0, 13.0);
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gw:.1}" rx="{rx:.1}" fill="{COLOR_BG}" stroke="{COLOR_ORANGE}" stroke-width="1.6" stroke-dasharray="4 3" />"##
            ));
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font:.1}" font-weight="700" fill="{COLOR_ORANGE}">{}</text>"##,
                cy + font * 0.35,
                xml_escape(&cell.label)
            ));
        }
        CellKind::Standard | CellKind::NotX => {
            let (stroke, fill) = param_style.unwrap_or((COLOR_BLUE, COLOR_BG));
            let rx = (gw * 0.16).clamp(4.0, 8.0);
            s.push_str(&format!(
                r##"<rect x="{gx:.1}" y="{gy:.1}" width="{gw:.1}" height="{gh:.1}" rx="{rx:.1}" fill="{fill}" stroke="{stroke}" stroke-width="2" />"##
            ));
            let chars = cell.label.chars().count();
            let font = match chars {
                0..=2 => (gw * 0.44).clamp(12.0, 24.0),
                3 => (gw * 0.32).clamp(10.0, 18.0),
                _ => (gw * 0.25).clamp(9.0, 14.0),
            };
            let mid_y = gy + gh * 0.5;
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist, QniJapaneseFallback, sans-serif" font-size="{font:.1}" font-weight="700" fill="{COLOR_TX}">{}</text>"##,
                mid_y + font * 0.36,
                xml_escape(&cell.label)
            ));
        }
    }

    // Angle sub-label below gate
    if show_sub_label {
        if let Some(angle) = cell.sub_label.as_deref() {
            let color = param_style
                .map(|(fg, _)| fg)
                .unwrap_or(if cell.is_param_angle {
                    COLOR_ORANGE
                } else {
                    COLOR_TX_2
                });
            let font = (gw * 0.24).clamp(9.5, 13.0);
            s.push_str(&format!(
                r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font:.1}" font-weight="700" fill="{color}">{}</text>"##,
                gy + gh + font + 2.0,
                xml_escape(&truncate_chars(angle, 10))
            ));
        }
    }

    // Classical flag badge below gate (or below angle)
    if let Some(flag) = cell.flag.as_deref() {
        let font = (gw * 0.22).clamp(9.0, 12.0);
        let extra = if cell.sub_label.is_some() {
            font + 4.0
        } else {
            0.0
        };
        s.push_str(&format!(
            r##"<text x="{cx:.1}" y="{:.1}" text-anchor="middle" font-family="Geist Mono, monospace" font-size="{font:.1}" font-weight="700" fill="{COLOR_CYAN}">{}</text>"##,
            gy + gh + font + 2.0 + extra,
            xml_escape(&truncate_chars(flag, 10))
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
    fn rejects_invalid_or_oversized_json() {
        let renderer = OgpRenderer::new(Path::new("/nonexistent")).expect("renderer");
        assert!(renderer.render_circuit_png("not-json").is_err());
        let huge = "a".repeat(MAX_CIRCUIT_JSON_BYTES + 1);
        assert!(renderer.render_circuit_png(&huge).is_err());
    }
}
