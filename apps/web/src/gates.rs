#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GateKind {
    H,
    Control,
    AntiControl,
    XControl,
    XAntiControl,
    YControl,
    YAntiControl,
    ZParityControl,
    XParityControl,
    YParityControl,
    SampleDisplay,
    BlochDisplay,
    Measurement,
    ZDetectControlReset,
    XDetectControlReset,
    YDetectControlReset,
    XDetector,
    YDetector,
    ProbabilityDisplay,
    AmplitudeDisplay,
    DensityMatrixDisplay,
    Spacer,
    Write0,
    Write1,
    WritePlus,
    WriteMinus,
    WriteI,
    WriteMinusI,
    PostSelectOff,
    PostSelectOn,
    PostSelectAntiX,
    PostSelectX,
    PostSelectAntiY,
    PostSelectY,
    X,
    Y,
    Z,
    SqrtX,
    SqrtXDagger,
    SqrtY,
    SqrtYDagger,
    QuarterX,
    QuarterXDagger,
    QuarterY,
    QuarterYDagger,
    S,
    SDagger,
    T,
    TDagger,
    Phase,
    Rx,
    Ry,
    Rz,
    Rxx,
    Ryy,
    Rzz,
    Swap,
    QftGate,
    QftDaggerGate,
    ReverseBits,
    PhaseGradient,
    Increment,
    Decrement,
}

mod angle;
pub(crate) use angle::{normalize_param_name, AngleExpr, CircuitParameters, ParametricAngle};
mod controls;
pub(crate) use controls::ColumnControls;
mod flag;
pub(crate) use flag::{FlagCondition, FlagName, GateFlag};
mod span;
pub(crate) use span::GateSpan;
mod info;
pub(crate) use info::{Amp, GateInfo};
mod params;
#[cfg(test)]
pub(crate) use params::GATE_UNCONDITIONAL;
pub(crate) use params::{
    gate_params, gate_params_controlled, phase_params, rx_params, ry_params, rz_params, GateParams,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct GateSpec {
    pub(crate) kind: GateKind,
    pub(crate) url_token: &'static str,
    pub(crate) resizable_span: bool,
}

const GATE_SPECS: [GateSpec; 63] = [
    GateSpec {
        kind: GateKind::ZParityControl,
        url_token: "zpar",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::XParityControl,
        url_token: "xpar",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::YParityControl,
        url_token: "ypar",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::SampleDisplay,
        url_token: "Sample",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::H,
        url_token: "H",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Control,
        url_token: "•",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::AntiControl,
        url_token: "◦",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::XControl,
        url_token: "•x",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::XAntiControl,
        url_token: "◦x",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::YControl,
        url_token: "•y",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::YAntiControl,
        url_token: "◦y",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::BlochDisplay,
        url_token: "Bloch",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Measurement,
        url_token: "Measure",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::ZDetectControlReset,
        url_token: "ZDetectControlReset",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::ProbabilityDisplay,
        url_token: "Probability",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::AmplitudeDisplay,
        url_token: "Amps",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::DensityMatrixDisplay,
        url_token: "Density",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::Spacer,
        url_token: "…",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Write0,
        url_token: "|0>",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Write1,
        url_token: "|1>",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::WritePlus,
        url_token: "|+>",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::WriteMinus,
        url_token: "|->",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::WriteI,
        url_token: "|i>",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::WriteMinusI,
        url_token: "|-i>",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::X,
        url_token: "X",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Y,
        url_token: "Y",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Z,
        url_token: "Z",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::SqrtX,
        url_token: "X^½",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::SqrtXDagger,
        url_token: "X^-½",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::SqrtY,
        url_token: "Y^½",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::SqrtYDagger,
        url_token: "Y^-½",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::QuarterX,
        url_token: "X^¼",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::QuarterXDagger,
        url_token: "X^-¼",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::QuarterY,
        url_token: "Y^¼",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::QuarterYDagger,
        url_token: "Y^-¼",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::S,
        url_token: "S",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::SDagger,
        url_token: "S†",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::T,
        url_token: "T",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::TDagger,
        url_token: "T†",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Phase,
        url_token: "P",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Rx,
        url_token: "Rx",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Ry,
        url_token: "Ry",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Rz,
        url_token: "Rz",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Rxx,
        url_token: "Rxx",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Ryy,
        url_token: "Ryy",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Rzz,
        url_token: "Rzz",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Swap,
        url_token: "Swap",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::QftGate,
        url_token: "QFT",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::QftDaggerGate,
        url_token: "QFT†",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::ReverseBits,
        url_token: "rev",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::PhaseGradient,
        url_token: "PhaseGradient",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::XDetectControlReset,
        url_token: "XDetectControlReset",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::YDetectControlReset,
        url_token: "YDetectControlReset",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::Increment,
        url_token: "inc",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::Decrement,
        url_token: "dec",
        resizable_span: true,
    },
    GateSpec {
        kind: GateKind::PostSelectOff,
        url_token: "|0⟩⟨0|",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::PostSelectOn,
        url_token: "|1⟩⟨1|",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::PostSelectAntiX,
        url_token: "|+⟩⟨+|",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::PostSelectX,
        url_token: "|-⟩⟨-|",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::PostSelectAntiY,
        url_token: "|i⟩⟨i|",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::PostSelectY,
        url_token: "|-i⟩⟨-i|",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::XDetector,
        url_token: "XDetector",
        resizable_span: false,
    },
    GateSpec {
        kind: GateKind::YDetector,
        url_token: "YDetector",
        resizable_span: false,
    },
];

pub(crate) const SAMPLE_MAX_SPAN: usize = 8;

pub(crate) const PALETTE_GATES_ROW1: [GateKind; 27] = [
    GateKind::H,
    GateKind::X,
    GateKind::Y,
    GateKind::Z,
    GateKind::SqrtX,
    GateKind::S,
    GateKind::SDagger,
    GateKind::T,
    GateKind::TDagger,
    GateKind::Phase,
    GateKind::Rx,
    GateKind::Ry,
    GateKind::Rz,
    GateKind::Rzz,
    GateKind::Increment,
    GateKind::Decrement,
    GateKind::QftGate,
    GateKind::QftDaggerGate,
    GateKind::SqrtXDagger,
    GateKind::SqrtY,
    GateKind::SqrtYDagger,
    GateKind::QuarterX,
    GateKind::QuarterXDagger,
    GateKind::QuarterY,
    GateKind::QuarterYDagger,
    GateKind::Rxx,
    GateKind::Ryy,
];
pub(crate) const PALETTE_GATES_ROW2: [GateKind; 30] = [
    GateKind::Swap,
    GateKind::Control,
    GateKind::AntiControl,
    GateKind::ZParityControl,
    GateKind::XParityControl,
    GateKind::Write0,
    GateKind::Write1,
    GateKind::WritePlus,
    GateKind::WriteMinus,
    GateKind::WriteI,
    GateKind::WriteMinusI,
    GateKind::Measurement,
    GateKind::ZDetectControlReset,
    GateKind::XDetector,
    GateKind::YDetector,
    GateKind::PostSelectOff,
    GateKind::PostSelectOn,
    GateKind::PostSelectAntiX,
    GateKind::PostSelectX,
    GateKind::PostSelectAntiY,
    GateKind::PostSelectY,
    GateKind::YParityControl,
    GateKind::XControl,
    GateKind::XAntiControl,
    GateKind::YControl,
    GateKind::YAntiControl,
    GateKind::ReverseBits,
    GateKind::PhaseGradient,
    GateKind::XDetectControlReset,
    GateKind::YDetectControlReset,
];
pub(crate) const PALETTE_RIGHT_GATES: [GateKind; 6] = [
    GateKind::BlochDisplay,
    GateKind::ProbabilityDisplay,
    GateKind::SampleDisplay,
    GateKind::AmplitudeDisplay,
    GateKind::DensityMatrixDisplay,
    GateKind::Spacer,
];
pub(crate) const PALETTE_GATE_COUNT: usize =
    PALETTE_GATES_ROW1.len() + PALETTE_GATES_ROW2.len() + PALETTE_RIGHT_GATES.len();
pub(crate) const PALETTE_GATES_ROW1_INDICES: [usize; 27] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 38, 36, 37, 22, 23, 45, 46, 47, 48, 49, 50, 51, 53,
    54,
];
pub(crate) const PALETTE_GATES_ROW2_INDICES: [usize; 30] = [
    13, 14, 15, 31, 32, 17, 18, 39, 40, 41, 42, 19, 26, 34, 35, 27, 28, 29, 30, 43, 44, 52, 55, 56,
    57, 58, 59, 60, 61, 62,
];
pub(crate) const PALETTE_RIGHT_INDICES: [usize; 6] = [16, 20, 33, 24, 25, 21];

pub(crate) fn default_palette_angle(kind: GateKind) -> Option<ParametricAngle> {
    match kind {
        GateKind::Phase
        | GateKind::Rx
        | GateKind::Ry
        | GateKind::Rz
        | GateKind::Rxx
        | GateKind::Ryy
        | GateKind::Rzz => Some(ParametricAngle::default()),
        _ => None,
    }
}

pub(crate) fn palette_gate_kind(index: usize) -> Option<GateKind> {
    if let Some(pos) = PALETTE_GATES_ROW1_INDICES
        .iter()
        .position(|candidate| *candidate == index)
    {
        return Some(PALETTE_GATES_ROW1[pos]);
    }
    if let Some(pos) = PALETTE_GATES_ROW2_INDICES
        .iter()
        .position(|candidate| *candidate == index)
    {
        return Some(PALETTE_GATES_ROW2[pos]);
    }
    PALETTE_RIGHT_INDICES
        .iter()
        .position(|candidate| *candidate == index)
        .map(|pos| PALETTE_RIGHT_GATES[pos])
}

impl GateKind {
    pub(crate) fn is_postselection(self) -> bool {
        matches!(
            self,
            Self::PostSelectOff
                | Self::PostSelectOn
                | Self::PostSelectAntiX
                | Self::PostSelectX
                | Self::PostSelectAntiY
                | Self::PostSelectY
        )
    }

    pub(crate) fn is_sampled_measurement(self) -> bool {
        matches!(self, Self::Measurement | Self::XDetector | Self::YDetector)
    }

    pub(crate) fn spec(self) -> &'static GateSpec {
        GATE_SPECS
            .iter()
            .find(|spec| spec.kind == self)
            .expect("GateKind must have a GateSpec")
    }

    pub(crate) fn from_url_token(token: &str) -> Option<Self> {
        match token {
            "|X⟩⟨X|" => return Some(Self::PostSelectAntiY),
            "|/⟩⟨/|" => return Some(Self::PostSelectY),
            "⊖" => return Some(Self::XControl),
            "⊕" => return Some(Self::XAntiControl),
            "(/)" => return Some(Self::YControl),
            "⊗" => return Some(Self::YAntiControl),
            _ => {}
        }
        GATE_SPECS
            .iter()
            .find(|spec| spec.url_token == token)
            .map(|spec| spec.kind)
    }

    pub(crate) const fn is_write(self) -> bool {
        matches!(
            self,
            GateKind::Write0
                | GateKind::Write1
                | GateKind::WritePlus
                | GateKind::WriteMinus
                | GateKind::WriteI
                | GateKind::WriteMinusI
        )
    }

    pub(crate) fn is_resizable_span(self) -> bool {
        self.spec().resizable_span
    }

    pub(crate) fn max_resizable_span(self, qubit_capacity: usize) -> usize {
        match self {
            GateKind::ProbabilityDisplay
            | GateKind::AmplitudeDisplay
            | GateKind::ReverseBits
            | GateKind::PhaseGradient
            | GateKind::Increment
            | GateKind::Decrement => qubit_capacity.min(16),
            GateKind::DensityMatrixDisplay => qubit_capacity.min(8),
            GateKind::SampleDisplay => qubit_capacity.min(SAMPLE_MAX_SPAN),
            _ => qubit_capacity,
        }
        .max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacer_keeps_stable_palette_id() {
        assert_eq!(palette_gate_kind(21), Some(GateKind::Spacer));
    }

    #[test]
    fn second_palette_gate_row_excludes_spacer() {
        assert!(!PALETTE_GATES_ROW2.contains(&GateKind::Spacer));
    }

    #[test]
    fn postselection_url_round_trip_preserves_exact_projector_tokens() {
        let json = r#"{"cols":[["|0⟩⟨0|"],["|1⟩⟨1|"],["|+⟩⟨+|"],["|-⟩⟨-|"]]}"#;
        let circuit = crate::url_circuit::parse_circuit_json(json);
        assert_eq!(
            crate::url_circuit::circuit_to_json(
                &circuit.gates,
                &circuit.blocks,
                &circuit.title,
                crate::qubit_count::QubitCount::try_new(1).unwrap()
            ),
            json
        );
    }

    #[test]
    fn postselection_titles_name_the_kept_state() {
        assert_eq!(
            [
                GateKind::PostSelectOff,
                GateKind::PostSelectOn,
                GateKind::PostSelectAntiX,
                GateKind::PostSelectX
            ]
            .map(|kind| kind.info().name),
            [
                "Postselect |0⟩",
                "Postselect |1⟩",
                "Postselect |+⟩",
                "Postselect |−⟩"
            ]
        );
    }

    #[test]
    fn sample_info_explicitly_describes_no_collapse() {
        assert!(GateKind::SampleDisplay
            .info()
            .paragraphs
            .iter()
            .any(|text| text.contains("without changing or collapsing")));
    }

    #[test]
    fn sample_display_is_resizable_span() {
        assert!(GateKind::SampleDisplay.is_resizable_span());
    }

    #[test]
    fn sample_span_follows_a_smaller_capacity() {
        assert_eq!(GateKind::SampleDisplay.max_resizable_span(2), 2);
    }

    #[test]
    fn sample_span_is_limited_to_eight_wires() {
        assert_eq!(GateKind::SampleDisplay.max_resizable_span(16), 8);
    }

    #[test]
    fn sample_max_span_matches_shader() {
        let declaration = format!("const SAMPLE_MAX_SPAN: u32 = {SAMPLE_MAX_SPAN}u;");
        assert!(include_str!("gpu/shaders/probability_render.wgsl").contains(&declaration));
    }

    #[test]
    fn sample_max_span_matches_qiskit_backend() {
        let declaration = format!("SAMPLE_DISPLAY_MAX_SPAN = {SAMPLE_MAX_SPAN}\n");
        assert!(
            include_str!("../../qiskit-backend/src/qni_qiskit_backend/circuit.py")
                .contains(&declaration)
        );
    }

    #[test]
    fn new_palette_entries_have_stable_indices() {
        assert_eq!(
            [26, 31, 32, 33].map(palette_gate_kind),
            [
                Some(GateKind::ZDetectControlReset),
                Some(GateKind::ZParityControl),
                Some(GateKind::XParityControl),
                Some(GateKind::SampleDisplay),
            ]
        );
    }

    #[test]
    fn postselection_does_not_accept_classical_flags() {
        assert_eq!(
            ["|0⟩⟨0|<a", "|1⟩⟨1|<a", "|+⟩⟨+|<a", "|-⟩⟨-|<a"].map(GateFlag::split_token),
            [None, None, None, None]
        );
    }

    #[test]
    fn detectors_do_not_accept_measurement_flags() {
        let flag = GateFlag::Set(FlagName::parse("outcome").unwrap());
        assert_eq!(
            [
                GateKind::Measurement,
                GateKind::XDetector,
                GateKind::YDetector
            ]
            .map(|kind| flag.fits(kind)),
            [true, false, false]
        );
    }

    #[test]
    fn postselection_tokens_have_appended_palette_ids() {
        let tokens = ["|0⟩⟨0|", "|1⟩⟨1|", "|+⟩⟨+|", "|-⟩⟨-|"];
        assert_eq!(
            tokens.map(|token| {
                GateKind::from_url_token(token).and_then(|kind| {
                    (0..PALETTE_GATE_COUNT).find(|&id| palette_gate_kind(id) == Some(kind))
                })
            }),
            [Some(27), Some(28), Some(29), Some(30)]
        );
    }

    #[test]
    fn detector_palette_ids_follow_historical_gates() {
        assert_eq!(
            [
                palette_gate_kind(26),
                palette_gate_kind(34),
                palette_gate_kind(35),
            ],
            [
                Some(GateKind::ZDetectControlReset),
                Some(GateKind::XDetector),
                Some(GateKind::YDetector),
            ]
        );
    }

    #[test]
    fn sampled_measurements_include_both_detectors() {
        assert_eq!(
            [
                GateKind::Measurement,
                GateKind::XDetector,
                GateKind::YDetector,
                GateKind::H
            ]
            .map(GateKind::is_sampled_measurement),
            [true, true, true, false]
        );
    }

    #[test]
    fn palette_contains_every_gate_spec_exactly_once() {
        let mut palette: Vec<_> = (0..PALETTE_GATE_COUNT)
            .map(|index| palette_gate_kind(index).unwrap().spec().url_token)
            .collect();
        let mut specs: Vec<_> = GATE_SPECS.iter().map(|spec| spec.url_token).collect();
        palette.sort_unstable();
        specs.sort_unstable();
        assert_eq!(palette, specs);
    }

    #[test]
    fn phase_palette_default_angle_is_pi_over_two() {
        assert_eq!(
            default_palette_angle(GateKind::Phase).unwrap().label(),
            "π/2"
        );
    }

    #[test]
    fn rx_palette_default_angle_is_pi_over_two() {
        assert_eq!(default_palette_angle(GateKind::Rx).unwrap().label(), "π/2");
    }

    #[test]
    fn ry_palette_default_angle_is_pi_over_two() {
        assert_eq!(default_palette_angle(GateKind::Ry).unwrap().label(), "π/2");
    }

    #[test]
    fn rz_palette_default_angle_is_pi_over_two() {
        assert_eq!(default_palette_angle(GateKind::Rz).unwrap().label(), "π/2");
    }

    #[test]
    fn arithmetic_specs_and_palette_ids_are_stable() {
        assert_eq!(
            [36, 37].map(|id| palette_gate_kind(id).map(|kind| (
                kind,
                kind.spec().url_token,
                kind.is_resizable_span()
            ))),
            [
                Some((GateKind::Increment, "inc", true)),
                Some((GateKind::Decrement, "dec", true))
            ]
        );
    }

    #[test]
    fn rzz_palette_default_angle_is_pi_over_two() {
        assert_eq!(default_palette_angle(GateKind::Rzz).unwrap().label(), "π/2");
    }

    #[test]
    fn arithmetic_palette_entries_follow_rotations_without_widening_palette() {
        let rzz = PALETTE_GATES_ROW1
            .iter()
            .position(|kind| *kind == GateKind::Rzz)
            .unwrap();
        assert_eq!(
            &PALETTE_GATES_ROW1[rzz + 1..rzz + 3],
            &[GateKind::Increment, GateKind::Decrement]
        );
    }

    #[test]
    fn arithmetic_does_not_extend_ifable() {
        assert_eq!(
            ["inc1<a", "dec16<a", "inc<a", "dec<a"].map(GateFlag::split_token),
            [None, None, None, None]
        );
    }

    #[test]
    fn equatorial_write_url_round_trip_preserves_tokens() {
        let json = r#"{"cols":[["|+>"],["|->"],["|i>"],["|-i>"]]}"#;
        let circuit = crate::url_circuit::parse_circuit_json(json);
        assert_eq!(
            crate::url_circuit::circuit_to_json(
                &circuit.gates,
                &circuit.blocks,
                &circuit.title,
                crate::qubit_count::QubitCount::try_new(1).unwrap()
            ),
            json
        );
    }

    #[test]
    fn equatorial_write_specs_and_palette_ids_are_stable() {
        assert_eq!(
            [39, 40, 41, 42].map(|id| palette_gate_kind(id).map(|kind| (
                kind,
                kind.spec().url_token,
                kind.is_write()
            ))),
            [
                Some((GateKind::WritePlus, "|+>", true)),
                Some((GateKind::WriteMinus, "|->", true)),
                Some((GateKind::WriteI, "|i>", true)),
                Some((GateKind::WriteMinusI, "|-i>", true)),
            ]
        );
    }

    #[test]
    fn xy_controls_decode_canonical_and_quirk_tokens() {
        assert_eq!(
            ["•x", "◦x", "•y", "◦y", "⊖", "⊕", "(/)", "⊗"].map(GateKind::from_url_token),
            [
                Some(GateKind::XControl),
                Some(GateKind::XAntiControl),
                Some(GateKind::YControl),
                Some(GateKind::YAntiControl),
                Some(GateKind::XControl),
                Some(GateKind::XAntiControl),
                Some(GateKind::YControl),
                Some(GateKind::YAntiControl),
            ]
        );
    }
}
