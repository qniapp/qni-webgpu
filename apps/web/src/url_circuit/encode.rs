use crate::app::{CircuitBlocks, PlacedGate};
#[cfg(test)]
use crate::gates::ParametricAngle;
use crate::gates::{AngleExpr, CircuitParameters, GateKind, SAMPLE_MAX_SPAN};
use crate::qubit_count::QubitCount;

use super::EMPTY_CIRCUIT_JSON;

/// Serialise the circuit to qni's `{"cols":[...]}` JSON shape. Returns
/// `EMPTY_CIRCUIT_JSON` if there are no gates, no blocks, and no title.
///
/// Each entry of `cols` is one column; each column is an array indexed
/// by wire (qubit) number, with `1` for an empty wire and the gate's
/// token otherwise. Trailing `1`s in a column are stripped to match
/// Quirk / qni's compact JSON; a column with no gates at all (which
/// shouldn't happen post-`compact_empty_steps`) becomes `[1]`.
///
/// Each circuit block is written as an `["{<label>"]` column before its
/// first column and a `["}"]` column after its last one.
///
/// A non-empty `title` follows `cols` as in qni's `toJson`:
/// `{"cols":[...],"title":"..."}`.
pub(crate) fn circuit_to_json(
    placed_gates: &[PlacedGate],
    blocks: &CircuitBlocks,
    title: &str,
    qubit_count: QubitCount,
) -> String {
    circuit_to_json_with_params(
        placed_gates,
        blocks,
        &CircuitParameters::default(),
        title,
        qubit_count,
    )
}

pub(crate) fn circuit_to_json_with_params(
    placed_gates: &[PlacedGate],
    blocks: &CircuitBlocks,
    params: &CircuitParameters,
    title: &str,
    qubit_count: QubitCount,
) -> String {
    if placed_gates.is_empty() && blocks.is_empty() && title.is_empty() {
        return EMPTY_CIRCUIT_JSON.to_string();
    }
    let mut cols = gate_columns_json(placed_gates, None, qubit_count, blocks.column_count());
    // Insert markers back to front so earlier column indices stay valid.
    for block in blocks.iter().rev() {
        debug_assert!(
            !block.label().is_empty(),
            "an empty block label serialises as the invalid `{{` marker"
        );
        cols.insert(block.end().as_usize(), r#"["}"]"#.to_string());
        cols.insert(
            block.start().as_usize(),
            format!(r#"["{{{}"]"#, json_escape(block.label())),
        );
    }
    let cols = cols.join(",");
    let used_params: Vec<String> = params
        .iter()
        .filter(|(name, _)| {
            placed_gates
                .iter()
                .any(|gate| gate.angle.as_ref().and_then(AngleExpr::param_name) == Some(*name))
        })
        .map(|(name, angle)| {
            format!(
                r#""{}":"{}""#,
                json_escape(name),
                json_escape(&angle.url_label())
            )
        })
        .collect();
    let mut out = format!(r#"{{"cols":[{cols}]"#);
    if !used_params.is_empty() {
        out.push_str(r#","params":{"#);
        out.push_str(&used_params.join(","));
        out.push('}');
    }
    if !title.is_empty() {
        out.push_str(&format!(r#","title":"{}""#, json_escape(title)));
    }
    out.push('}');
    out
}

#[cfg(test)]
pub(crate) fn circuit_columns_to_json(
    placed_gates: &[PlacedGate],
    qubit_count: QubitCount,
) -> String {
    circuit_columns_to_json_resolved(placed_gates, &CircuitParameters::default(), qubit_count)
}

pub(crate) fn circuit_columns_to_json_resolved(
    placed_gates: &[PlacedGate],
    params: &CircuitParameters,
    qubit_count: QubitCount,
) -> String {
    format!(
        "[{}]",
        gate_columns_json(placed_gates, Some(params), qubit_count, 0).join(",")
    )
}

fn gate_columns_json(
    placed_gates: &[PlacedGate],
    resolve_params: Option<&CircuitParameters>,
    qubit_count: QubitCount,
    min_columns: usize,
) -> Vec<String> {
    let Some(bucket_count) = placed_gates
        .iter()
        .map(|gate| gate.column.as_usize().checked_add(1))
        .try_fold(min_columns, |count, end| end.map(|end| count.max(end)))
    else {
        return Vec::new();
    };
    let mut buckets: Vec<Vec<&PlacedGate>> = vec![Vec::new(); bucket_count];
    for gate in placed_gates {
        buckets[gate.column.as_usize()].push(gate);
    }

    let mut cols: Vec<String> = Vec::with_capacity(buckets.len());
    for bucket in &buckets {
        let mut entries: Vec<String> = (0..qubit_count.get()).map(|_| "1".to_string()).collect();
        for gate in bucket {
            let mut token = gate_token(
                gate.kind,
                gate.span.get(),
                gate.angle.as_ref(),
                resolve_params,
            );
            // qni `gate-element-helpers.js` `tI` / `tF`: `X<name` / `Measure>name`.
            if let Some(flag) = &gate.flag {
                token.push_str(&flag.token_suffix());
            }
            if gate.wire.as_usize() < entries.len() {
                entries[gate.wire.as_usize()] = format!("\"{}\"", json_escape(&token));
            }
        }
        while entries.last().is_some_and(|s| s == "1") {
            entries.pop();
        }
        if entries.is_empty() {
            entries.push("1".to_string());
        }
        cols.push(format!("[{}]", entries.join(",")));
    }
    cols
}

/// Map a gate kind + span + optional angle string to its URL token.
///
/// `angle` is `Some` only for parametric gates and is emitted as
/// `Base(<angle>)` with `/` replaced by `_` so the literal fits cleanly
/// into URL fragments — mirroring qni's `phase-gate-element.ts::toJson`.
/// Palette drops store the explicit default `π/2`; `None` is kept for bare
/// legacy tokens and emits bare `"Base"`.
fn gate_token(
    kind: GateKind,
    span: usize,
    angle: Option<&AngleExpr>,
    resolve_params: Option<&CircuitParameters>,
) -> String {
    let spec = kind.spec();
    match kind {
        GateKind::Phase | GateKind::Rx | GateKind::Ry | GateKind::Rz | GateKind::Rzz => {
            format_parametric(spec.url_token, angle, resolve_params)
        }
        GateKind::QftGate | GateKind::QftDaggerGate => {
            format!("{}{}", spec.url_token, span.max(1))
        }
        GateKind::ProbabilityDisplay => {
            let span = span.clamp(1, 16);
            if span == 1 {
                spec.url_token.to_string()
            } else {
                format!("{}{}", spec.url_token, span)
            }
        }
        GateKind::Increment | GateKind::Decrement | GateKind::AmplitudeDisplay => {
            format!("{}{}", spec.url_token, span.clamp(1, 16))
        }
        GateKind::SampleDisplay => format!("{}{}", spec.url_token, span.clamp(1, SAMPLE_MAX_SPAN)),
        GateKind::DensityMatrixDisplay => {
            let span = span.clamp(1, 8);
            if span == 1 {
                spec.url_token.to_string()
            } else {
                format!("{}{}", spec.url_token, span)
            }
        }
        _ => spec.url_token.to_string(),
    }
}

fn format_parametric(
    base: &str,
    angle: Option<&AngleExpr>,
    resolve_params: Option<&CircuitParameters>,
) -> String {
    match (angle, resolve_params) {
        (Some(angle), Some(params)) => format!("{}({})", base, angle.resolve(params).url_label()),
        (Some(angle), None) => format!("{}({})", base, angle.url_label()),
        (None, _) => base.to_string(),
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0}'..='\u{1f}' => out.push_str(&format!("\\u{:04x}", u32::from(ch))),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::PlacedGate;

    fn qubit_count(value: usize) -> QubitCount {
        QubitCount::try_new(value).expect("test qubit count must be non-zero")
    }

    #[test]
    #[should_panic(expected = "empty block label")]
    fn empty_block_label_never_reaches_the_json() {
        let mut blocks = CircuitBlocks::default();
        blocks
            .push(
                String::new(),
                crate::app::CircuitColumnIndex::new(0),
                crate::app::CircuitColumnIndex::new(1),
            )
            .expect("the range is valid");
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::H,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        let _ = circuit_to_json(&[gate], &blocks, "", qubit_count(1));
    }

    #[test]
    fn amplitude_span_one_serializes_with_suffix() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::AmplitudeDisplay,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["Amps1"]]}"#
        );
    }

    #[test]
    fn amplitude_span_sixteen_serializes_with_suffix() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::AmplitudeDisplay,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::try_new(16).unwrap(),
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(16)),
            r#"{"cols":[["Amps16"]]}"#
        );
    }

    #[test]
    fn parametric_angle_serializes_normalized_url_label() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::Phase,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            Some(AngleExpr::Fixed(
                ParametricAngle::parse_qni("4π/8").unwrap(),
            )),
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["P(π_2)"]]}"#
        );
    }

    #[test]
    fn parametric_angle_serializes_four_pi_as_zero() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::Phase,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            Some(AngleExpr::Fixed(ParametricAngle::parse_qni("4π").unwrap())),
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["P(0)"]]}"#
        );
    }

    #[test]
    fn bare_phase_angle_serializes_without_angle() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::Phase,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["P"]]}"#
        );
    }

    #[test]
    fn bare_rx_angle_serializes_without_angle() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::Rx,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["Rx"]]}"#
        );
    }

    #[test]
    fn bare_ry_angle_serializes_without_angle() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::Ry,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["Ry"]]}"#
        );
    }

    #[test]
    fn bare_rz_angle_serializes_without_angle() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::Rz,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["Rz"]]}"#
        );
    }

    #[test]
    fn nonzero_column_serializes_as_later_cols_entry() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::H,
            crate::app::CircuitColumnIndex::new(1),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[[1],["H"]]}"#
        );
    }

    #[test]
    fn density_span_one_serializes_without_suffix() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::DensityMatrixDisplay,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(1)),
            r#"{"cols":[["Density"]]}"#
        );
    }

    #[test]
    fn density_span_eight_serializes_with_suffix() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::DensityMatrixDisplay,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(0),
            crate::gates::GateSpan::try_new(8).unwrap(),
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(8)),
            r#"{"cols":[["Density8"]]}"#
        );
    }

    #[test]
    fn far_wire_gate_is_preserved_when_serialized_count_includes_it() {
        let gate = PlacedGate::new(
            crate::app::GateId::from_u32(1),
            GateKind::H,
            crate::app::CircuitColumnIndex::new(0),
            crate::app::WireIndex::new(32),
            crate::gates::GateSpan::SINGLE,
            None,
        );

        assert_eq!(
            circuit_to_json(&[gate], &CircuitBlocks::default(), "", qubit_count(33)),
            format!(r#"{{"cols":[[{},"H"]]}}"#, vec!["1"; 32].join(","))
        );
    }

    #[test]
    fn arithmetic_encoding_clamps_span_to_supported_family() {
        assert_eq!(
            [GateKind::Increment, GateKind::Decrement]
                .map(|kind| [0, 1, 16, 32].map(|span| gate_token(kind, span, None, None))),
            [
                [
                    "inc1".to_string(),
                    "inc1".to_string(),
                    "inc16".to_string(),
                    "inc16".to_string()
                ],
                [
                    "dec1".to_string(),
                    "dec1".to_string(),
                    "dec16".to_string(),
                    "dec16".to_string()
                ],
            ]
        );
    }

    #[test]
    fn shared_params_round_trip_and_expand_for_gpu_backend() {
        let json = r#"{"cols":[["H","H"],["Rzz(2γ)","Rzz(2γ)"],["Rx(-β)","Rx(-β)"]],"params":{"γ":"3π_8","β":"π_4","unused":"π_2"}}"#;
        let decoded = crate::url_circuit::parse_circuit_json(json);
        assert_eq!(decoded.params.len(), 2);
        assert_eq!(decoded.params.get("γ").unwrap().label(), "3π/8");
        assert_eq!(decoded.params.get("β").unwrap().label(), "π/4");
        assert!(decoded.params.get("unused").is_none());

        let reencoded = circuit_to_json_with_params(
            &decoded.gates,
            &decoded.blocks,
            &decoded.params,
            &decoded.title,
            qubit_count(2),
        );
        assert_eq!(
            reencoded,
            r#"{"cols":[["H","H"],["Rzz(2γ)","Rzz(2γ)"],["Rx(-β)","Rx(-β)"]],"params":{"γ":"3π_8","β":"π_4"}}"#
        );

        let gpu_cols =
            circuit_columns_to_json_resolved(&decoded.gates, &decoded.params, qubit_count(2));
        assert_eq!(
            gpu_cols,
            r#"[["H","H"],["Rzz(3π_4)","Rzz(3π_4)"],["Rx(-π_4)","Rx(-π_4)"]]"#
        );
    }
}
