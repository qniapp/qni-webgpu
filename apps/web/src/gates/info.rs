use super::GateKind;
use crate::locale::Locale;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GateInfo {
    pub(crate) name: &'static str,
    pub(crate) paragraphs: &'static [&'static str],
    pub(crate) transitions: &'static [GateTransition],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Amp {
    pub(crate) re: f32,
    pub(crate) im: f32,
}

impl Amp {
    pub(crate) fn probability(self) -> f32 {
        self.re * self.re + self.im * self.im
    }

    pub(crate) fn phase(self) -> f32 {
        self.im.atan2(self.re)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct GateTransition {
    pub(crate) from: [Amp; 2],
    pub(crate) to: [Amp; 2],
}

impl GateKind {
    pub(crate) fn info(self) -> GateInfo {
        const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;
        const Z: Amp = Amp { re: 0.0, im: 0.0 };
        const ONE: Amp = Amp { re: 1.0, im: 0.0 };
        const NEG_ONE: Amp = Amp { re: -1.0, im: 0.0 };
        const PI: Amp = Amp { re: 0.0, im: 1.0 };
        const NEG_I: Amp = Amp { re: 0.0, im: -1.0 };
        const ISQ: Amp = Amp {
            re: INV_SQRT2,
            im: 0.0,
        };
        const NEG_ISQ: Amp = Amp {
            re: -INV_SQRT2,
            im: 0.0,
        };
        const I_ISQ: Amp = Amp {
            re: 0.0,
            im: INV_SQRT2,
        };
        const NEG_I_ISQ: Amp = Amp {
            re: 0.0,
            im: -INV_SQRT2,
        };
        const HALF_PLUS_HALF_I: Amp = Amp { re: 0.5, im: 0.5 };
        const HALF_MINUS_HALF_I: Amp = Amp { re: 0.5, im: -0.5 };
        const NEG_HALF_MINUS_HALF_I: Amp = Amp { re: -0.5, im: -0.5 };
        const NEG_HALF_PLUS_HALF_I: Amp = Amp { re: -0.5, im: 0.5 };
        const ISQ_PLUS_I_ISQ: Amp = Amp {
            re: INV_SQRT2,
            im: INV_SQRT2,
        };
        const ISQ_MINUS_I_ISQ: Amp = Amp {
            re: INV_SQRT2,
            im: -INV_SQRT2,
        };
        const Q_C: f32 = 0.5 + 0.5 * INV_SQRT2;
        const Q_D: f32 = 0.5 - 0.5 * INV_SQRT2;
        const Q_S: f32 = 0.5 * INV_SQRT2;
        const Q_CP_S: Amp = Amp { re: Q_C, im: Q_S };
        const Q_CM_S: Amp = Amp { re: Q_C, im: -Q_S };
        const Q_DP_S: Amp = Amp { re: Q_D, im: Q_S };
        const Q_DM_S: Amp = Amp { re: Q_D, im: -Q_S };
        const Q_SP_D: Amp = Amp { re: Q_S, im: Q_D };
        const Q_SM_D: Amp = Amp { re: Q_S, im: -Q_D };
        const Q_NSP_D: Amp = Amp { re: -Q_S, im: Q_D };
        const Q_NSM_D: Amp = Amp { re: -Q_S, im: -Q_D };
        const KET0: [Amp; 2] = [ONE, Z];
        const KET1: [Amp; 2] = [Z, ONE];

        match self {
            GateKind::H => GateInfo {
                name: "Hadamard Gate",
                paragraphs: &[
                    "Creates an equal superposition.",
                    "Rotates 180° around the (X+Z)/√2 axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [ISQ, NEG_ISQ],
                    },
                ],
            },
            GateKind::X => GateInfo {
                name: "NOT Gate (Pauli X Gate)",
                paragraphs: &[
                    "Flips |0⟩ and |1⟩.",
                    "Rotates 180° around the X axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET1,
                    },
                    GateTransition {
                        from: KET1,
                        to: KET0,
                    },
                ],
            },
            GateKind::Y => GateInfo {
                name: "Pauli Y Gate",
                paragraphs: &[
                    "Flips |0⟩ and |1⟩ with a phase shift.",
                    "Rotates 180° around the Y axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [Z, PI],
                    },
                    GateTransition {
                        from: KET1,
                        to: [NEG_I, Z],
                    },
                ],
            },
            GateKind::Z => GateInfo {
                name: "Pauli Z Gate",
                paragraphs: &[
                    "Flips the phase of |1⟩.",
                    "Rotates 180° around the Z axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, NEG_ONE],
                    },
                ],
            },
            GateKind::SqrtX => GateInfo {
                name: "X^½ Gate (Square Root of NOT)",
                paragraphs: &[
                    "Applies half of a NOT (X) gate.",
                    "Rotates 90° (π/2) around the X axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [HALF_PLUS_HALF_I, HALF_MINUS_HALF_I],
                    },
                    GateTransition {
                        from: KET1,
                        to: [HALF_MINUS_HALF_I, HALF_PLUS_HALF_I],
                    },
                ],
            },
            GateKind::SqrtXDagger => GateInfo {
                name: "X^-½ Gate (Inverse of X^½)",
                paragraphs: &[
                    "Inverse of the X^½ gate.",
                    "Rotates −90° (−π/2) around the X axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [HALF_MINUS_HALF_I, HALF_PLUS_HALF_I],
                    },
                    GateTransition {
                        from: KET1,
                        to: [HALF_PLUS_HALF_I, HALF_MINUS_HALF_I],
                    },
                ],
            },
            GateKind::SqrtY => GateInfo {
                name: "Y^½ Gate (Square Root of Y)",
                paragraphs: &[
                    "Applies half of a Pauli Y gate.",
                    "Rotates 90° (π/2) around the Y axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [HALF_PLUS_HALF_I, HALF_PLUS_HALF_I],
                    },
                    GateTransition {
                        from: KET1,
                        to: [NEG_HALF_MINUS_HALF_I, HALF_PLUS_HALF_I],
                    },
                ],
            },
            GateKind::SqrtYDagger => GateInfo {
                name: "Y^-½ Gate (Inverse of Y^½)",
                paragraphs: &[
                    "Inverse of the Y^½ gate.",
                    "Rotates −90° (−π/2) around the Y axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [HALF_MINUS_HALF_I, NEG_HALF_PLUS_HALF_I],
                    },
                    GateTransition {
                        from: KET1,
                        to: [HALF_MINUS_HALF_I, HALF_MINUS_HALF_I],
                    },
                ],
            },
            GateKind::QuarterX => GateInfo {
                name: "X^¼ Gate",
                paragraphs: &[
                    "Applies a quarter of a NOT (X) gate.",
                    "Rotates 45° (π/4) around the X axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [Q_CP_S, Q_DM_S],
                    },
                    GateTransition {
                        from: KET1,
                        to: [Q_DM_S, Q_CP_S],
                    },
                ],
            },
            GateKind::QuarterXDagger => GateInfo {
                name: "X^-¼ Gate",
                paragraphs: &[
                    "Inverse of the X^¼ gate.",
                    "Rotates −45° (−π/4) around the X axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [Q_CM_S, Q_DP_S],
                    },
                    GateTransition {
                        from: KET1,
                        to: [Q_DP_S, Q_CM_S],
                    },
                ],
            },
            GateKind::QuarterY => GateInfo {
                name: "Y^¼ Gate",
                paragraphs: &[
                    "Applies a quarter of a Pauli Y gate.",
                    "Rotates 45° (π/4) around the Y axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [Q_CP_S, Q_SP_D],
                    },
                    GateTransition {
                        from: KET1,
                        to: [Q_NSM_D, Q_CP_S],
                    },
                ],
            },
            GateKind::QuarterYDagger => GateInfo {
                name: "Y^-¼ Gate",
                paragraphs: &[
                    "Inverse of the Y^¼ gate.",
                    "Rotates −45° (−π/4) around the Y axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [Q_CM_S, Q_NSP_D],
                    },
                    GateTransition {
                        from: KET1,
                        to: [Q_SM_D, Q_CM_S],
                    },
                ],
            },
            GateKind::S => GateInfo {
                name: "S Gate",
                paragraphs: &[
                    "Applies a phase of e^(iπ/2) = i to |1⟩.",
                    "Rotates 90° (π/2) around the Z axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, PI],
                    },
                ],
            },
            GateKind::SDagger => GateInfo {
                name: "S† Gate",
                paragraphs: &[
                    "Applies a phase of e^(-iπ/2) = −i to |1⟩.",
                    "Rotates −90° (−π/2) around the Z axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, NEG_I],
                    },
                ],
            },
            GateKind::T => GateInfo {
                name: "T Gate",
                paragraphs: &[
                    "Applies a phase of e^(iπ/4) to |1⟩.",
                    "Rotates 45° (π/4) around the Z axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, ISQ_PLUS_I_ISQ],
                    },
                ],
            },
            GateKind::TDagger => GateInfo {
                name: "T† Gate",
                paragraphs: &[
                    "Applies a phase of e^(-iπ/4) to |1⟩.",
                    "Rotates −45° (−π/4) around the Z axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, ISQ_MINUS_I_ISQ],
                    },
                ],
            },
            GateKind::Phase => GateInfo {
                name: "Phase Gate",
                paragraphs: &[
                    "Applies a phase of e^(iφ) to |1⟩ (default φ = π/2).",
                    "Rotates φ around the Z axis.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, PI],
                    },
                ],
            },
            GateKind::Rx => GateInfo {
                name: "Rx Gate",
                paragraphs: &[
                    "Rotates around the X-axis by the angle θ.",
                    "The default θ = π/2.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, NEG_I_ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [NEG_I_ISQ, ISQ],
                    },
                ],
            },
            GateKind::Ry => GateInfo {
                name: "Ry Gate",
                paragraphs: &[
                    "Rotates around the Y-axis by the angle θ.",
                    "The default θ = π/2.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [NEG_ISQ, ISQ],
                    },
                ],
            },
            GateKind::Rz => GateInfo {
                name: "Rz Gate",
                paragraphs: &[
                    "Rotates around the Z-axis by the angle θ.",
                    "The default θ = π/2.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ_MINUS_I_ISQ, Z],
                    },
                    GateTransition {
                        from: KET1,
                        to: [Z, ISQ_PLUS_I_ISQ],
                    },
                ],
            },
            GateKind::Rxx => GateInfo {
                name: "Rxx Gate",
                paragraphs: &[
                    "Rotates the XX parity of paired qubits by angle θ (exp(-iθ/2 X⊗X)).",
                    "Place two Rxx gates in the same column (default θ = π/2).",
                ],
                transitions: &[],
            },
            GateKind::Ryy => GateInfo {
                name: "Ryy Gate",
                paragraphs: &[
                    "Rotates the YY parity of paired qubits by angle θ (exp(-iθ/2 Y⊗Y)).",
                    "Place two Ryy gates in the same column (default θ = π/2).",
                ],
                transitions: &[],
            },
            GateKind::Rzz => GateInfo {
                name: "Rzz Gate",
                paragraphs: &[
                    "Rotates the ZZ parity of paired qubits by angle θ (exp(-iθ/2 Z⊗Z)).",
                    "Place two Rzz gates in the same column (default θ = π/2).",
                ],
                transitions: &[],
            },
            GateKind::QftGate => GateInfo {
                name: "Quantum Fourier Transform Gate",
                paragraphs: &["Transforms to/from phase frequency space."],
                transitions: &[],
            },
            GateKind::QftDaggerGate => GateInfo {
                name: "Inverse Quantum Fourier Transform Gate",
                paragraphs: &["Transforms to/from phase frequency space."],
                transitions: &[],
            },
            GateKind::ReverseBits => GateInfo {
                name: "Reverse Bits Gate",
                paragraphs: &[
                    "Swaps qubits into the opposite order.",
                    "Resize to cover 1 to 16 wires.",
                ],
                transitions: &[],
            },
            GateKind::PhaseGradient => GateInfo {
                name: "Phase Gradient Gate",
                paragraphs: &[
                    "Phases each basis state |k⟩ by π·k / 2ⁿ.",
                    "Resize to cover 1 to 16 wires.",
                ],
                transitions: &[],
            },
            GateKind::Increment => GateInfo {
                name: "Increment Gate",
                paragraphs: &[
                    "Adds one modulo 2^n to the covered register.",
                    "The top wire is the least-significant bit. Resize to cover 1–16 wires.",
                ],
                transitions: &[],
            },
            GateKind::Decrement => GateInfo {
                name: "Decrement Gate",
                paragraphs: &[
                    "Subtracts one modulo 2^n from the covered register.",
                    "The top wire is the least-significant bit. Resize to cover 1–16 wires.",
                ],
                transitions: &[],
            },
            GateKind::Swap => GateInfo {
                name: "Swap Gate",
                paragraphs: &[
                    "Swap the values of two qubits.",
                    "(Place two in the same step.)",
                ],
                transitions: &[],
            },
            GateKind::Control => GateInfo {
                name: "Control Gate",
                paragraphs: &[
                    "Conditions on a qubit being |1⟩.",
                    "Same-column gates apply only when |1⟩.",
                ],
                transitions: &[],
            },
            GateKind::AntiControl => GateInfo {
                name: "Anti Control Gate",
                paragraphs: &[
                    "Conditions on a qubit being |0⟩.",
                    "Same-column gates apply only when |0⟩.",
                ],
                transitions: &[],
            },
            GateKind::XControl => GateInfo {
                name: "X Control Gate",
                paragraphs: &[
                    "Conditions on a qubit being |−⟩.",
                    "Same-column gates apply only when |−⟩.",
                ],
                transitions: &[],
            },
            GateKind::XAntiControl => GateInfo {
                name: "X Anti Control Gate",
                paragraphs: &[
                    "Conditions on a qubit being |+⟩.",
                    "Same-column gates apply only when |+⟩.",
                ],
                transitions: &[],
            },
            GateKind::YControl => GateInfo {
                name: "Y Control Gate",
                paragraphs: &[
                    "Conditions on a qubit being in state |-i⟩.",
                    "Gates in the same step only apply to states meeting the condition.",
                ],
                transitions: &[],
            },
            GateKind::YAntiControl => GateInfo {
                name: "Y Anti Control Gate",
                paragraphs: &[
                    "Conditions on a qubit being in state |i⟩.",
                    "Gates in the same step only apply to states meeting the condition.",
                ],
                transitions: &[],
            },
            GateKind::ZParityControl | GateKind::XParityControl | GateKind::YParityControl => {
                GateInfo {
                    name: match self {
                        GateKind::ZParityControl => "Z Parity Control",
                        GateKind::XParityControl => "X Parity Control",
                        _ => "Y Parity Control",
                    },
                    paragraphs: &[
                        "Applies the column when an odd number of parity controls are satisfied.",
                        "Zpar, Xpar, and Ypar use the Z, X, and Y bases. Ordinary controls are combined by AND.",
                    ],
                    transitions: &[],
                }
            }
            GateKind::SampleDisplay => GateInfo {
                name: "Sample Display",
                paragraphs: &[
                    "Shows one sampled bit string without changing or collapsing the state.",
                    "Use controls to see conditional samples. Resize to cover one to eight wires.",
                ],
                transitions: &[],
            },
            GateKind::BlochDisplay => GateInfo {
                name: "Bloch Sphere Display",
                paragraphs: &["Shows a wire's local state as a point on the Bloch sphere."],
                transitions: &[],
            },
            GateKind::Write0 => GateInfo {
                name: "|0⟩ Operation",
                paragraphs: &[
                    "(Re)sets a qubit to state |0⟩.",
                    "Non-unitary: discards the prior state.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET0,
                    },
                    GateTransition {
                        from: KET1,
                        to: KET0,
                    },
                ],
            },
            GateKind::Write1 => GateInfo {
                name: "|1⟩ Operation",
                paragraphs: &[
                    "(Re)sets a qubit to state |1⟩.",
                    "Non-unitary: discards the prior state.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: KET1,
                    },
                    GateTransition {
                        from: KET1,
                        to: KET1,
                    },
                ],
            },
            GateKind::WritePlus => GateInfo {
                name: "|+⟩ Operation",
                paragraphs: &[
                    "(Re)sets a qubit to state |+⟩.",
                    "Non-unitary: discards the prior state.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [ISQ, ISQ],
                    },
                ],
            },
            GateKind::WriteMinus => GateInfo {
                name: "|−⟩ Operation",
                paragraphs: &[
                    "(Re)sets a qubit to state |−⟩.",
                    "Non-unitary: discards the prior state.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, NEG_ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [ISQ, NEG_ISQ],
                    },
                ],
            },
            GateKind::WriteI => GateInfo {
                name: "|i⟩ Operation",
                paragraphs: &[
                    "(Re)sets a qubit to state |i⟩.",
                    "Non-unitary: discards the prior state.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, I_ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [ISQ, I_ISQ],
                    },
                ],
            },
            GateKind::WriteMinusI => GateInfo {
                name: "|−i⟩ Operation",
                paragraphs: &[
                    "(Re)sets a qubit to state |−i⟩.",
                    "Non-unitary: discards the prior state.",
                ],
                transitions: &[
                    GateTransition {
                        from: KET0,
                        to: [ISQ, NEG_I_ISQ],
                    },
                    GateTransition {
                        from: KET1,
                        to: [ISQ, NEG_I_ISQ],
                    },
                ],
            },
            GateKind::ZDetectControlReset => GateInfo {
                name: "Z Detect-Control-Reset",
                paragraphs: &[
                    "Samples Z at the start of the column.",
                    "Controls operations in this column when the result is 1, then resets to |0⟩ at the end.",
                    "Measurement gates ignore controls. Display blocks show conditional results.",
                ],
                transitions: &[],
            },
            GateKind::XDetectControlReset => GateInfo {
                name: "X Detect-Control-Reset",
                paragraphs: &[
                    "Samples X at the start of the column.",
                    "Controls operations in this column when the result is |-⟩, then resets to |+⟩ at the end.",
                    "Measurement gates ignore controls. Display blocks show conditional results.",
                ],
                transitions: &[],
            },
            GateKind::YDetectControlReset => GateInfo {
                name: "Y Detect-Control-Reset",
                paragraphs: &[
                    "Samples Y at the start of the column.",
                    "Controls operations in this column when the result is |-i⟩, then resets to |i⟩ at the end.",
                    "Measurement gates ignore controls. Display blocks show conditional results.",
                ],
                transitions: &[],
            },
            GateKind::PostSelectOff => GateInfo {
                name: "Postselect |0⟩",
                paragraphs: &[
                    "Keeps only |0⟩ and renormalizes.",
                    "Non-unitary: rejects |1⟩ (0%).",
                ],
                transitions: &[],
            },
            GateKind::PostSelectOn => GateInfo {
                name: "Postselect |1⟩",
                paragraphs: &[
                    "Keeps only |1⟩ and renormalizes.",
                    "Non-unitary: rejects |0⟩ (0%).",
                ],
                transitions: &[],
            },
            GateKind::PostSelectAntiX => GateInfo {
                name: "Postselect |+⟩",
                paragraphs: &[
                    "Keeps only |+⟩ and renormalizes.",
                    "Non-unitary: rejects |−⟩ (0%).",
                ],
                transitions: &[],
            },
            GateKind::PostSelectX => GateInfo {
                name: "Postselect |−⟩",
                paragraphs: &[
                    "Keeps only |−⟩ and renormalizes.",
                    "Non-unitary: rejects |+⟩ (0%).",
                ],
                transitions: &[],
            },
            GateKind::PostSelectAntiY => GateInfo {
                name: "Postselect |i⟩",
                paragraphs: &[
                    "Keeps only |i⟩ and renormalizes.",
                    "Non-unitary: rejects |−i⟩ (0%).",
                ],
                transitions: &[],
            },
            GateKind::PostSelectY => GateInfo {
                name: "Postselect |−i⟩",
                paragraphs: &[
                    "Keeps only |−i⟩ and renormalizes.",
                    "Non-unitary: rejects |i⟩ (0%).",
                ],
                transitions: &[],
            },
            GateKind::XDetector => GateInfo {
                name: "X Detector",
                paragraphs: &[
                    "Samples the negative X eigenstate, or its joint subspace with column controls.",
                    "0 = no click; 1 = click. Without controls these mean +1 and -1 eigenvalues.",
                    "Without controls, equivalent to H → Measurement → H.",
                ],
                transitions: &[],
            },
            GateKind::YDetector => GateInfo {
                name: "Y Detector",
                paragraphs: &[
                    "Samples the negative Y eigenstate, or its joint subspace with column controls.",
                    "0 = no click; 1 = click. Without controls these mean +1 and -1 eigenvalues.",
                    "Without controls, equivalent to S† → H → Measurement → H → S.",
                ],
                transitions: &[],
            },
            GateKind::Measurement => GateInfo {
                name: "Measurement Gate",
                paragraphs: &["Measures whether a qubit is ON or OFF."],
                transitions: &[],
            },
            GateKind::ProbabilityDisplay => GateInfo {
                name: "Probability Display",
                paragraphs: &[
                    "Shows probabilities of outcomes if a measurement was performed.",
                    "Use controls to see conditional probabilities.",
                ],
                transitions: &[],
            },
            GateKind::AmplitudeDisplay => GateInfo {
                name: "Amplitude Display",
                paragraphs: &[
                    "Shows complex amplitudes for a span of qubits.",
                    "Use controls to see conditional amplitudes.",
                ],
                transitions: &[],
            },
            GateKind::DensityMatrixDisplay => GateInfo {
                name: "Density Matrix Display",
                paragraphs: &[
                    "Shows the reduced density matrix for a span of qubits.",
                    "Use controls to see conditional local mixed states.",
                ],
                transitions: &[],
            },
            GateKind::Spacer => GateInfo {
                name: "Spacer Gate",
                paragraphs: &["A gate with no effect."],
                transitions: &[],
            },
        }
    }

    pub(crate) fn localized_info(self, locale: Locale) -> GateInfo {
        let base = self.info();
        let (name, paragraphs): (&'static str, &'static [&'static str]) = match locale {
            Locale::En => return base,
            Locale::Ja => match self {
                GateKind::H => (
                    "アダマールゲート",
                    &[
                        "等しい重ね合わせ状態を作ります。",
                        "(X+Z)/√2 軸まわりに 180° 回転します。",
                    ],
                ),
                GateKind::X => (
                    "NOT ゲート (パウリ X ゲート)",
                    &[
                        "量子ビットの |0⟩ と |1⟩ を入れ替えます。",
                        "X 軸まわりに 180° 回転します。",
                    ],
                ),
                GateKind::Y => (
                    "パウリ Y ゲート",
                    &[
                        "|0⟩ と |1⟩ を入れ替え、位相も回転します。",
                        "Y 軸まわりに 180° 回転します。",
                    ],
                ),
                GateKind::Z => (
                    "パウリ Z ゲート",
                    &[
                        "|1⟩ の位相を反転します。",
                        "Z 軸まわりに 180° 回転します。",
                    ],
                ),
                GateKind::SqrtX => (
                    "X^½ ゲート (NOT の平方根)",
                    &[
                        "NOT (X) ゲートの半分の操作を行います。",
                        "X 軸まわりに 90° (π/2) 回転します。",
                    ],
                ),
                GateKind::SqrtXDagger => (
                    "X^-½ ゲート (X^½ の逆)",
                    &[
                        "X^½ ゲートの逆操作を行います。",
                        "X 軸まわりに −90° (−π/2) 回転します。",
                    ],
                ),
                GateKind::SqrtY => (
                    "Y^½ ゲート (Y の平方根)",
                    &[
                        "パウリ Y ゲートの半分の操作を行います。",
                        "Y 軸まわりに 90° (π/2) 回転します。",
                    ],
                ),
                GateKind::SqrtYDagger => (
                    "Y^-½ ゲート (Y^½ の逆)",
                    &[
                        "Y^½ ゲートの逆操作を行います。",
                        "Y 軸まわりに −90° (−π/2) 回転します。",
                    ],
                ),
                GateKind::QuarterX => (
                    "X^¼ ゲート",
                    &[
                        "NOT (X) ゲートの 1/4 の操作を行います。",
                        "X 軸まわりに 45° (π/4) 回転します。",
                    ],
                ),
                GateKind::QuarterXDagger => (
                    "X^-¼ ゲート",
                    &[
                        "X^¼ ゲートの逆操作を行います。",
                        "X 軸まわりに −45° (−π/4) 回転します。",
                    ],
                ),
                GateKind::QuarterY => (
                    "Y^¼ ゲート",
                    &[
                        "パウリ Y ゲートの 1/4 の操作を行います。",
                        "Y 軸まわりに 45° (π/4) 回転します。",
                    ],
                ),
                GateKind::QuarterYDagger => (
                    "Y^-¼ ゲート",
                    &[
                        "Y^¼ ゲートの逆操作を行います。",
                        "Y 軸まわりに −45° (−π/4) 回転します。",
                    ],
                ),
                GateKind::S => (
                    "S ゲート",
                    &[
                        "|1⟩ に e^(iπ/2) = i の位相を掛けます。",
                        "Z 軸まわりに 90° (π/2) 回転します。",
                    ],
                ),
                GateKind::SDagger => (
                    "S† ゲート",
                    &[
                        "|1⟩ に e^(-iπ/2) = −i の位相を掛けます。",
                        "Z 軸まわりに −90° (−π/2) 回転します。",
                    ],
                ),
                GateKind::T => (
                    "T ゲート",
                    &[
                        "|1⟩ に e^(iπ/4) の位相を掛けます。",
                        "Z 軸まわりに 45° (π/4) 回転します。",
                    ],
                ),
                GateKind::TDagger => (
                    "T† ゲート",
                    &[
                        "|1⟩ に e^(-iπ/4) の位相を掛けます。",
                        "Z 軸まわりに −45° (−π/4) 回転します。",
                    ],
                ),
                GateKind::Phase => (
                    "位相ゲート",
                    &[
                        "|1⟩ に e^(iφ) の位相を掛けます (初期値 φ = π/2)。",
                        "Z 軸まわりに φ 回転します。",
                    ],
                ),
                GateKind::Rx => (
                    "Rx ゲート",
                    &[
                        "X 軸まわりに角度 θ だけ回転します。",
                        "初期値は θ = π/2 です。",
                    ],
                ),
                GateKind::Ry => (
                    "Ry ゲート",
                    &[
                        "Y 軸まわりに角度 θ だけ回転します。",
                        "初期値は θ = π/2 です。",
                    ],
                ),
                GateKind::Rz => (
                    "Rz ゲート",
                    &[
                        "Z 軸まわりに角度 θ だけ回転します。",
                        "初期値は θ = π/2 です。",
                    ],
                ),
                GateKind::Rxx => (
                    "Rxx ゲート",
                    &[
                        "同じ列に置いた 2 量子ビットの X 基底パリティに応じて位相を ±θ/2 回転します。",
                        "初期値は θ = π/2 です。",
                    ],
                ),
                GateKind::Ryy => (
                    "Ryy ゲート",
                    &[
                        "同じ列に置いた 2 量子ビットの Y 基底パリティに応じて位相を ±θ/2 回転します。",
                        "初期値は θ = π/2 です。",
                    ],
                ),
                GateKind::Rzz => (
                    "Rzz ゲート",
                    &[
                        "同じ列に置いた 2 量子ビットのパリティに応じて位相を ±θ/2 回転します。",
                        "初期値は θ = π/2 です。",
                    ],
                ),
                GateKind::QftGate => (
                    "量子フーリエ変換ゲート",
                    &["位相の周波数空間へ変換します。"],
                ),
                GateKind::QftDaggerGate => (
                    "逆量子フーリエ変換ゲート",
                    &["位相の周波数空間から逆変換します。"],
                ),
                GateKind::ReverseBits => (
                    "ビット反転ゲート",
                    &[
                        "範囲内の量子ビットの状態を逆に入れ替えます。",
                        "1〜16 本に伸縮できます。",
                    ],
                ),
                GateKind::PhaseGradient => (
                    "位相シフトゲート",
                    &[
                        "状態 |k⟩ に π·k / 2ⁿ の位相回転を加えます。",
                        "1〜16 本に伸縮できます。",
                    ],
                ),
                GateKind::Increment => (
                    "インクリメントゲート",
                    &[
                        "範囲内のレジスタに 2^n を法として 1 を加算します。",
                        "一番上のワイヤが最下位ビットです。1〜16 本に伸縮できます。",
                    ],
                ),
                GateKind::Decrement => (
                    "デクリメントゲート",
                    &[
                        "範囲内のレジスタから 2^n を法として 1 を減算します。",
                        "一番上のワイヤが最下位ビットです。1〜16 本に伸縮できます。",
                    ],
                ),
                GateKind::Swap => (
                    "スワップゲート",
                    &[
                        "2 つの量子ビットの状態を入れ替えます。",
                        "(同じ列に 2 つ配置します。)",
                    ],
                ),
                GateKind::Control => (
                    "制御ゲート",
                    &[
                        "量子ビットが |1⟩ のときを条件にします。",
                        "同じ列のゲートは |1⟩ の状態にだけ作用します。",
                    ],
                ),
                GateKind::AntiControl => (
                    "反制御ゲート",
                    &[
                        "量子ビットが |0⟩ のときを条件にします。",
                        "同じ列のゲートは |0⟩ の状態にだけ作用します。",
                    ],
                ),
                GateKind::XControl => (
                    "X 制御ゲート",
                    &[
                        "量子ビットが |−⟩ のときを条件にします。",
                        "同じ列のゲートは |−⟩ の状態にだけ作用します。",
                    ],
                ),
                GateKind::XAntiControl => (
                    "X 反制御ゲート",
                    &[
                        "量子ビットが |+⟩ のときを条件にします。",
                        "同じ列のゲートは |+⟩ の状態にだけ作用します。",
                    ],
                ),
                GateKind::YControl => (
                    "Y 制御ゲート",
                    &[
                        "量子ビットが |-i⟩ のときを条件にします。",
                        "同じ列のゲートは条件を満たす状態にだけ作用します。",
                    ],
                ),
                GateKind::YAntiControl => (
                    "Y 反制御ゲート",
                    &[
                        "量子ビットが |i⟩ のときを条件にします。",
                        "同じ列のゲートは条件を満たす状態にだけ作用します。",
                    ],
                ),
                GateKind::ZParityControl => (
                    "Z パリティ制御",
                    &[
                        "条件を満たすパリティ制御が奇数個のとき列の操作を適用します。",
                        "Zpar は Z 基底、Xpar は X 基底を使います。通常の制御とは AND で結合されます。",
                    ],
                ),
                GateKind::XParityControl => (
                    "X パリティ制御",
                    &[
                        "条件を満たすパリティ制御が奇数個のとき列の操作を適用します。",
                        "Zpar / Xpar / Ypar は Z / X / Y 基底を使います。通常の制御とは AND で結合されます。",
                    ],
                ),
                GateKind::YParityControl => (
                    "Y パリティ制御",
                    &[
                        "条件を満たすパリティ制御が奇数個のとき列の操作を適用します。",
                        "Zpar / Xpar / Ypar は Z / X / Y 基底を使います。通常の制御とは AND で結合されます。",
                    ],
                ),
                GateKind::SampleDisplay => (
                    "サンプル表示ブロック",
                    &[
                        "状態を変えたり収縮させたりせず、1 つのビット列をサンプリングして表示します。",
                        "制御と組み合わせると条件付きサンプルが見られます。1〜8 本に伸縮できます。",
                    ],
                ),
                GateKind::BlochDisplay => (
                    "ブロッホ球表示ブロック",
                    &["ワイヤの局所状態をブロッホ球上の点として表示します。"],
                ),
                GateKind::Write0 => (
                    "|0⟩ 初期化操作",
                    &[
                        "量子ビットを |0⟩ 状態に初期化します。",
                        "非ユニタリ操作で、元の状態を破棄します。",
                    ],
                ),
                GateKind::Write1 => (
                    "|1⟩ 初期化操作",
                    &[
                        "量子ビットを |1⟩ 状態に初期化します。",
                        "非ユニタリ操作で、元の状態を破棄します。",
                    ],
                ),
                GateKind::WritePlus => (
                    "|+⟩ 初期化操作",
                    &[
                        "量子ビットを |+⟩ 状態に初期化します。",
                        "非ユニタリ操作で、元の状態を破棄します。",
                    ],
                ),
                GateKind::WriteMinus => (
                    "|−⟩ 初期化操作",
                    &[
                        "量子ビットを |−⟩ 状態に初期化します。",
                        "非ユニタリ操作で、元の状態を破棄します。",
                    ],
                ),
                GateKind::WriteI => (
                    "|i⟩ 初期化操作",
                    &[
                        "量子ビットを |i⟩ 状態に初期化します。",
                        "非ユニタリ操作で、元の状態を破棄します。",
                    ],
                ),
                GateKind::WriteMinusI => (
                    "|−i⟩ 初期化操作",
                    &[
                        "量子ビットを |−i⟩ 状態に初期化します。",
                        "非ユニタリ操作で、元の状態を破棄します。",
                    ],
                ),
                GateKind::ZDetectControlReset => (
                    "Z 検出・制御・リセット",
                    &[
                        "列の先頭で Z 基底を標本測定します。",
                        "結果が 1 のとき同じ列の操作を制御し、列の終端で |0⟩ にリセットします。",
                        "測定ゲートは制御を無視します。表示ブロックは条件付き結果を表示します。",
                    ],
                ),
                GateKind::XDetectControlReset => (
                    "X 検出・制御・リセット",
                    &[
                        "列の先頭で X 基底を標本測定します。",
                        "結果が |-⟩ のとき同じ列の操作を制御し、列の終端で |+⟩ にリセットします。",
                        "測定ゲートは制御を無視します。表示ブロックは条件付き結果を表示します。",
                    ],
                ),
                GateKind::YDetectControlReset => (
                    "Y 検出・制御・リセット",
                    &[
                        "列の先頭で Y 基底を標本測定します。",
                        "結果が |-i⟩ のとき同じ列の操作を制御し、列の終端で |i⟩ にリセットします。",
                        "測定ゲートは制御を無視します。表示ブロックは条件付き結果を表示します。",
                    ],
                ),
                GateKind::PostSelectOff => (
                    "|0⟩ 事後選択",
                    &[
                        "|0⟩ の結果だけを残して再正規化します。",
                        "非ユニタリ操作で、|1⟩ は棄却されます。",
                    ],
                ),
                GateKind::PostSelectOn => (
                    "|1⟩ 事後選択",
                    &[
                        "|1⟩ の結果だけを残して再正規化します。",
                        "非ユニタリ操作で、|0⟩ は棄却されます。",
                    ],
                ),
                GateKind::PostSelectAntiX => (
                    "|+⟩ 事後選択",
                    &[
                        "|+⟩ の結果だけを残して再正規化します。",
                        "非ユニタリ操作で、|−⟩ は棄却されます。",
                    ],
                ),
                GateKind::PostSelectX => (
                    "|−⟩ 事後選択",
                    &[
                        "|−⟩ の結果だけを残して再正規化します。",
                        "非ユニタリ操作で、|+⟩ は棄却されます。",
                    ],
                ),
                GateKind::PostSelectAntiY => (
                    "|i⟩ 事後選択",
                    &[
                        "|i⟩ の結果だけを残して再正規化します。",
                        "非ユニタリ操作で、|−i⟩ は棄却されます。",
                    ],
                ),
                GateKind::PostSelectY => (
                    "|−i⟩ 事後選択",
                    &[
                        "|−i⟩ の結果だけを残して再正規化します。",
                        "非ユニタリ操作で、|i⟩ は棄却されます。",
                    ],
                ),
                GateKind::XDetector => (
                    "X 軸検出器",
                    &[
                        "X の負の固有状態、または列の制御との結合部分空間を標本測定します。",
                        "0 = 不検出、1 = 検出。制御なしでは固有値 +1 と -1 に対応します。",
                        "制御なしでは H → 測定 → H と等価です。",
                    ],
                ),
                GateKind::YDetector => (
                    "Y 軸検出器",
                    &[
                        "Y の負の固有状態、または列の制御との結合部分空間を標本測定します。",
                        "0 = 不検出、1 = 検出。制御なしでは固有値 +1 と -1 に対応します。",
                        "制御なしでは S† → H → 測定 → H → S と等価です。",
                    ],
                ),
                GateKind::Measurement => (
                    "測定ゲート",
                    &["量子ビットが |1⟩ か |0⟩ かを測定します。"],
                ),
                GateKind::ProbabilityDisplay => (
                    "確率表示ブロック",
                    &[
                        "測定したときに各結果が得られる確率を表示します。",
                        "制御と組み合わせると条件付き確率を表示します。",
                    ],
                ),
                GateKind::AmplitudeDisplay => (
                    "振幅表示ブロック",
                    &[
                        "範囲内の量子ビットの複素振幅を表示します。",
                        "制御と組み合わせると条件付き振幅を表示します。",
                    ],
                ),
                GateKind::DensityMatrixDisplay => (
                    "密度行列表示ブロック",
                    &[
                        "範囲内の量子ビットの縮約密度行列を表示します。",
                        "制御と組み合わせると条件付きの局所混合状態を表示します。",
                    ],
                ),
                GateKind::Spacer => (
                    "スペーサーゲート",
                    &["状態に影響しない空きゲートです。"],
                ),
            },
            Locale::Zh => match self {
                GateKind::H => (
                    "阿达玛门",
                    &["创建等幅叠加态。", "绕 (X+Z)/√2 轴旋转 180°。"],
                ),
                GateKind::X => (
                    "非门 (泡利 X 门)",
                    &["交换量子比特的 |0⟩ 和 |1⟩ 分量。", "绕 X 轴旋转 180°。"],
                ),
                GateKind::Y => (
                    "泡利 Y 门",
                    &["交换 |0⟩ 和 |1⟩ 并旋转相位。", "绕 Y 轴旋转 180°。"],
                ),
                GateKind::Z => (
                    "泡利 Z 门",
                    &["翻转 |1⟩ 的相位。", "绕 Z 轴旋转 180°。"],
                ),
                GateKind::SqrtX => (
                    "X^½ 门 (非门平方根)",
                    &["执行一半的非门 (X) 操作。", "绕 X 轴旋转 90° (π/2)。"],
                ),
                GateKind::SqrtXDagger => (
                    "X^-½ 门 (X^½ 逆门)",
                    &["X^½ 门的逆操作。", "绕 X 轴旋转 −90° (−π/2)。"],
                ),
                GateKind::SqrtY => (
                    "Y^½ 门 (Y 门平方根)",
                    &["执行一半的泡利 Y 门操作。", "绕 Y 轴旋转 90° (π/2)。"],
                ),
                GateKind::SqrtYDagger => (
                    "Y^-½ 门 (Y^½ 逆门)",
                    &["Y^½ 门的逆操作。", "绕 Y 轴旋转 −90° (−π/2)。"],
                ),
                GateKind::QuarterX => (
                    "X^¼ 门",
                    &["执行 1/4 的非门 (X) 操作。", "绕 X 轴旋转 45° (π/4)。"],
                ),
                GateKind::QuarterXDagger => (
                    "X^-¼ 门",
                    &["X^¼ 门的逆操作。", "绕 X 轴旋转 −45° (−π/4)。"],
                ),
                GateKind::QuarterY => (
                    "Y^¼ 门",
                    &["执行 1/4 的泡利 Y 门操作。", "绕 Y 轴旋转 45° (π/4)。"],
                ),
                GateKind::QuarterYDagger => (
                    "Y^-¼ 门",
                    &["Y^¼ 门的逆操作。", "绕 Y 轴旋转 −45° (−π/4)。"],
                ),
                GateKind::S => (
                    "S 门",
                    &[
                        "对 |1⟩ 态施加 e^(iπ/2) = i 的相位。",
                        "绕 Z 轴旋转 90° (π/2)。",
                    ],
                ),
                GateKind::SDagger => (
                    "S† 门",
                    &[
                        "对 |1⟩ 态施加 e^(-iπ/2) = −i 的相位。",
                        "绕 Z 轴旋转 −90° (−π/2)。",
                    ],
                ),
                GateKind::T => (
                    "T 门",
                    &[
                        "对 |1⟩ 态施加 e^(iπ/4) 的相位。",
                        "绕 Z 轴旋转 45° (π/4)。",
                    ],
                ),
                GateKind::TDagger => (
                    "T† 门",
                    &[
                        "对 |1⟩ 态施加 e^(-iπ/4) 的相位。",
                        "绕 Z 轴旋转 −45° (−π/4)。",
                    ],
                ),
                GateKind::Phase => (
                    "相位门",
                    &[
                        "对 |1⟩ 态施加 e^(iφ) 的相位 (默认 φ = π/2)。",
                        "绕 Z 轴旋转 φ。",
                    ],
                ),
                GateKind::Rx => ("Rx 门", &["绕 X 轴旋转角度 θ。", "默认 θ = π/2。"]),
                GateKind::Ry => ("Ry 门", &["绕 Y 轴旋转角度 θ。", "默认 θ = π/2。"]),
                GateKind::Rz => ("Rz 门", &["绕 Z 轴旋转角度 θ。", "默认 θ = π/2。"]),
                GateKind::Rxx => (
                    "Rxx 门",
                    &[
                        "按同一列两个量子比特的 X 基奇偶旋转相位 ±θ/2。",
                        "默认 θ = π/2。",
                    ],
                ),
                GateKind::Ryy => (
                    "Ryy 门",
                    &[
                        "按同一列两个量子比特的 Y 基奇偶旋转相位 ±θ/2。",
                        "默认 θ = π/2。",
                    ],
                ),
                GateKind::Rzz => (
                    "Rzz 门",
                    &[
                        "按同一列两个量子比特的奇偶旋转相位 ±θ/2。",
                        "默认 θ = π/2。",
                    ],
                ),
                GateKind::QftGate => ("量子傅里叶变换门", &["转换到相位频率空间。"]),
                GateKind::QftDaggerGate => ("逆量子傅里叶变换门", &["从相位频率空间逆变换。"]),
                GateKind::ReverseBits => (
                    "比特反转门",
                    &["反转所覆盖的量子比特。", "可调整覆盖 1–16 条线。"],
                ),
                GateKind::PhaseGradient => (
                    "相位递增门",
                    &["对状态 |k⟩ 施加 π·k / 2ⁿ 相位旋转。", "可调整覆盖 1–16 条线。"],
                ),
                GateKind::Increment => (
                    "递增门",
                    &[
                        "对所覆盖的寄存器按模 2^n 加 1。",
                        "最上方量子线为最低有效位。可调整覆盖 1–16 条线。",
                    ],
                ),
                GateKind::Decrement => (
                    "递减门",
                    &[
                        "对所覆盖的寄存器按模 2^n 减 1。",
                        "最上方量子线为最低有效位。可调整覆盖 1–16 条线。",
                    ],
                ),
                GateKind::Swap => (
                    "交换门",
                    &["交换两个量子比特的值。", "(在同一列中放置两个。)"],
                ),
                GateKind::Control => (
                    "控制门",
                    &[
                        "以量子比特为 |1⟩ 作为条件。",
                        "同一列中的门仅作用于满足条件的状态。",
                    ],
                ),
                GateKind::AntiControl => (
                    "反控制门",
                    &[
                        "以量子比特为 |0⟩ 作为条件。",
                        "同一列中的门仅作用于满足条件的状态。",
                    ],
                ),
                GateKind::XControl => (
                    "X 控制门",
                    &[
                        "以量子比特为 |−⟩ 作为条件。",
                        "同一列中的门仅作用于满足条件的状态。",
                    ],
                ),
                GateKind::XAntiControl => (
                    "X 反控制门",
                    &[
                        "以量子比特为 |+⟩ 作为条件。",
                        "同一列中的门仅作用于满足条件的状态。",
                    ],
                ),
                GateKind::YControl => (
                    "Y 控制门",
                    &[
                        "以量子比特为 |-i⟩ 作为条件。",
                        "同一列中的门仅作用于满足条件的状态。",
                    ],
                ),
                GateKind::YAntiControl => (
                    "Y 反控制门",
                    &[
                        "以量子比特为 |i⟩ 作为条件。",
                        "同一列中的门仅作用于满足条件的状态。",
                    ],
                ),
                GateKind::ZParityControl => (
                    "Z 奇偶控制",
                    &[
                        "当满足条件的奇偶控制为奇数个时应用该列操作。",
                        "Zpar 使用 Z 基，Xpar 使用 X 基。普通控制按逻辑与组合。",
                    ],
                ),
                GateKind::XParityControl => (
                    "X 奇偶控制",
                    &[
                        "当满足条件的奇偶控制为奇数个时应用该列操作。",
                        "Zpar / Xpar / Ypar 使用 Z / X / Y 基。普通控制按逻辑与组合。",
                    ],
                ),
                GateKind::YParityControl => (
                    "Y 奇偶控制",
                    &[
                        "当满足条件的奇偶控制为奇数个时应用该列操作。",
                        "Zpar / Xpar / Ypar 使用 Z / X / Y 基。普通控制按逻辑与组合。",
                    ],
                ),
                GateKind::SampleDisplay => (
                    "采样显示",
                    &[
                        "在不改变或坍缩状态的情况下显示一个采样比特串。",
                        "配合控制门可查看条件采样。可调整覆盖 1–8 条线。",
                    ],
                ),
                GateKind::BlochDisplay => (
                    "布洛赫球显示",
                    &["将单条量子线的局部态显示为布洛赫球上的点。"],
                ),
                GateKind::Write0 => (
                    "|0⟩ 初始化操作",
                    &["将量子比特(重新)置为 |0⟩ 态。", "非幺正操作，会丢弃原有状态。"],
                ),
                GateKind::Write1 => (
                    "|1⟩ 初始化操作",
                    &["将量子比特(重新)置为 |1⟩ 态。", "非幺正操作，会丢弃原有状态。"],
                ),
                GateKind::WritePlus => (
                    "|+⟩ 初始化操作",
                    &["将量子比特(重新)置为 |+⟩ 态。", "非幺正操作，会丢弃原有状态。"],
                ),
                GateKind::WriteMinus => (
                    "|−⟩ 初始化操作",
                    &["将量子比特(重新)置为 |−⟩ 态。", "非幺正操作，会丢弃原有状态。"],
                ),
                GateKind::WriteI => (
                    "|i⟩ 初始化操作",
                    &["将量子比特(重新)置为 |i⟩ 态。", "非幺正操作，会丢弃原有状态。"],
                ),
                GateKind::WriteMinusI => (
                    "|−i⟩ 初始化操作",
                    &["将量子比特(重新)置为 |−i⟩ 态。", "非幺正操作，会丢弃原有状态。"],
                ),
                GateKind::ZDetectControlReset => (
                    "Z 检测-控制-重置",
                    &[
                        "在该列开始时按 Z 基采样。",
                        "结果为 1 时控制同列操作，并在列末尾重置为 |0⟩。",
                        "测量门会忽略控制。显示块会展示条件结果。",
                    ],
                ),
                GateKind::XDetectControlReset => (
                    "X 检测-控制-重置",
                    &[
                        "在该列开始时按 X 基采样。",
                        "结果为 |-⟩ 时控制同列操作，并在列末尾重置为 |+⟩。",
                        "测量门会忽略控制。显示块会展示条件结果。",
                    ],
                ),
                GateKind::YDetectControlReset => (
                    "Y 检测-控制-重置",
                    &[
                        "在该列开始时按 Y 基采样。",
                        "结果为 |-i⟩ 时控制同列操作，并在列末尾重置为 |i⟩。",
                        "测量门会忽略控制。显示块会展示条件结果。",
                    ],
                ),
                GateKind::PostSelectOff => (
                    "|0⟩ 后选择",
                    &["仅保留 |0⟩ 结果并重新归一化。", "非幺正操作，会丢弃 |1⟩ 态。"],
                ),
                GateKind::PostSelectOn => (
                    "|1⟩ 后选择",
                    &["仅保留 |1⟩ 结果并重新归一化。", "非幺正操作，会丢弃 |0⟩ 态。"],
                ),
                GateKind::PostSelectAntiX => (
                    "|+⟩ 后选择",
                    &["仅保留 |+⟩ 结果并重新归一化。", "非幺正操作，会丢弃 |−⟩ 态。"],
                ),
                GateKind::PostSelectX => (
                    "|−⟩ 后选择",
                    &["仅保留 |−⟩ 结果并重新归一化。", "非幺正操作，会丢弃 |+⟩ 态。"],
                ),
                GateKind::PostSelectAntiY => (
                    "|i⟩ 后选择",
                    &["仅保留 |i⟩ 结果并重新归一化。", "非幺正操作，会丢弃 |−i⟩ 态。"],
                ),
                GateKind::PostSelectY => (
                    "|−i⟩ 后选择",
                    &["仅保留 |−i⟩ 结果并重新归一化。", "非幺正操作，会丢弃 |i⟩ 态。"],
                ),
                GateKind::XDetector => (
                    "X 轴检测器",
                    &[
                        "对 X 负本征态或其与同列控制的联合子空间进行采样测量。",
                        "0 = 未触发，1 = 触发。无控制时对应本征值 +1 与 -1。",
                        "无控制时等价于 H → 测量 → H。",
                    ],
                ),
                GateKind::YDetector => (
                    "Y 轴检测器",
                    &[
                        "对 Y 负本征态或其与同列控制的联合子空间进行采样测量。",
                        "0 = 未触发，1 = 触发。无控制时对应本征值 +1 与 -1。",
                        "无控制时等价于 S† → H → 测量 → H → S。",
                    ],
                ),
                GateKind::Measurement => ("测量门", &["测量量子比特为 |1⟩ 还是 |0⟩。"]),
                GateKind::ProbabilityDisplay => (
                    "概率显示",
                    &[
                        "显示执行测量后各结果的概率。",
                        "配合控制门可查看条件概率。",
                    ],
                ),
                GateKind::AmplitudeDisplay => (
                    "振幅显示",
                    &[
                        "显示所覆盖量子比特的复数振幅。",
                        "配合控制门可查看条件振幅。",
                    ],
                ),
                GateKind::DensityMatrixDisplay => (
                    "密度矩阵显示",
                    &[
                        "显示所覆盖量子比特的约化密度矩阵。",
                        "配合控制门可查看条件局部混合态。",
                    ],
                ),
                GateKind::Spacer => ("占位门", &["不产生任何效果的空门。"]),
            },
        };
        GateInfo {
            name,
            paragraphs,
            transitions: base.transitions,
        }
    }

    pub(crate) fn category_chip_label(self, locale: Locale) -> Option<&'static str> {
        match self {
            GateKind::H
            | GateKind::X
            | GateKind::Y
            | GateKind::Z
            | GateKind::SqrtX
            | GateKind::SqrtXDagger
            | GateKind::SqrtY
            | GateKind::SqrtYDagger
            | GateKind::QuarterX
            | GateKind::QuarterXDagger
            | GateKind::QuarterY
            | GateKind::QuarterYDagger
            | GateKind::S
            | GateKind::SDagger
            | GateKind::T
            | GateKind::TDagger
            | GateKind::Phase
            | GateKind::Rx
            | GateKind::Ry
            | GateKind::Rz => Some(match locale {
                Locale::En => "1q Gate",
                Locale::Ja => "1q ゲート",
                Locale::Zh => "单比特门",
            }),
            GateKind::Write0
            | GateKind::Write1
            | GateKind::WritePlus
            | GateKind::WriteMinus
            | GateKind::WriteI
            | GateKind::WriteMinusI => Some(match locale {
                Locale::En => "Write",
                Locale::Ja => "初期化",
                Locale::Zh => "写入",
            }),
            GateKind::PostSelectOff
            | GateKind::PostSelectOn
            | GateKind::PostSelectAntiX
            | GateKind::PostSelectX
            | GateKind::PostSelectAntiY
            | GateKind::PostSelectY => Some(match locale {
                Locale::En => "Measure",
                Locale::Ja => "測定",
                Locale::Zh => "测量",
            }),
            GateKind::Control
            | GateKind::AntiControl
            | GateKind::XControl
            | GateKind::XAntiControl => Some(match locale {
                Locale::En => "Control",
                Locale::Ja => "制御",
                Locale::Zh => "控制",
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_localized_info_differs_from_english_for_hadamard() {
        assert_ne!(
            GateKind::H.localized_info(Locale::Ja).name,
            GateKind::H.localized_info(Locale::En).name
        );
    }

    #[test]
    fn chinese_localized_info_differs_from_english_for_hadamard() {
        assert_ne!(
            GateKind::H.localized_info(Locale::Zh).name,
            GateKind::H.localized_info(Locale::En).name
        );
    }

    #[test]
    fn localized_info_preserves_transitions_across_locales() {
        assert_eq!(
            GateKind::H.localized_info(Locale::Ja).transitions.len(),
            GateKind::H.info().transitions.len()
        );
    }

    #[test]
    fn quarter_turn_gate_transitions_match_gate_matrices() {
        let mismatches: Vec<GateKind> = [
            GateKind::QuarterX,
            GateKind::QuarterXDagger,
            GateKind::QuarterY,
            GateKind::QuarterYDagger,
        ]
        .into_iter()
        .filter(|&kind| {
            let m = crate::gates::params::gate_matrix(kind);
            let t = kind.info().transitions;
            if t.len() != 2 {
                return true;
            }
            let eq = |a: Amp, b: [f32; 2]| (a.re - b[0]).abs() < 1e-6 && (a.im - b[1]).abs() < 1e-6;
            !(eq(t[0].to[0], m.m00)
                && eq(t[0].to[1], m.m10)
                && eq(t[1].to[0], m.m01)
                && eq(t[1].to[1], m.m11))
        })
        .collect();
        assert_eq!(mismatches, Vec::new());
    }
}
