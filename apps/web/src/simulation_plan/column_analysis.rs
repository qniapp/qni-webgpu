use std::collections::BTreeMap;

use crate::app::PlacedGate;
use crate::gates::{AngleExpr, ColumnControls, GateFlag, GateKind};
use crate::qubit_count::QubitCount;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PhaseGroupKey<'a> {
    angle: AngleExpr,
    flag: Option<&'a GateFlag>,
}

impl<'a> PhaseGroupKey<'a> {
    pub(crate) fn of(gate: &'a PlacedGate) -> Option<Self> {
        (gate.kind == GateKind::Phase).then(|| Self {
            angle: gate.angle.clone().unwrap_or_default(),
            flag: gate.flag.as_ref(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct RzzGroupKey<'a> {
    kind: GateKind,
    angle: AngleExpr,
    flag: Option<&'a GateFlag>,
}

impl<'a> RzzGroupKey<'a> {
    pub(crate) fn of(gate: &'a PlacedGate) -> Option<Self> {
        matches!(gate.kind, GateKind::Rxx | GateKind::Ryy | GateKind::Rzz).then(|| Self {
            kind: gate.kind,
            angle: gate.angle.clone().unwrap_or_default(),
            flag: gate.flag.as_ref(),
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct AnalyzedColumn<'a> {
    pub(crate) slot: usize,
    gates: Vec<&'a PlacedGate>,
}

impl<'a> AnalyzedColumn<'a> {
    pub(crate) fn gates(&self) -> &[&'a PlacedGate] {
        &self.gates
    }
}

pub(crate) struct SimulationColumn<'a> {
    pub(crate) slot: usize,
    gates: Vec<&'a PlacedGate>,
    controls: ColumnControls,
}

impl<'a> SimulationColumn<'a> {
    pub(crate) fn gates(&self) -> &[&'a PlacedGate] {
        &self.gates
    }

    pub(crate) fn controls(&self) -> ColumnControls {
        self.controls
    }

    pub(crate) fn displays(&self, kind: GateKind) -> Vec<&'a PlacedGate> {
        let mut displays: Vec<_> = self
            .gates
            .iter()
            .copied()
            .filter(|gate| gate.kind == kind)
            .collect();
        displays.sort_by_key(|gate| gate.id);
        displays
    }
}

pub(crate) struct SimulationColumnAnalysis<'a> {
    columns: Vec<SimulationColumn<'a>>,
}

impl<'a> SimulationColumnAnalysis<'a> {
    pub(crate) fn from_gates(placed_gates: &'a [PlacedGate], qubits: QubitCount) -> Self {
        let grouped = ColumnAnalysis::from_gates(placed_gates, |gate| {
            gate.wire.is_within(qubits).then(|| gate.column.as_usize())
        });
        let columns = grouped
            .columns
            .into_iter()
            .map(|column| {
                let mut controls = ColumnControls::NONE;
                for gate in &column.gates {
                    let bit = gate
                        .wire
                        .to_qubit_bit(qubits)
                        .expect("simulation column wires are within the register");
                    match gate.kind {
                        GateKind::Control
                        | GateKind::XControl
                        | GateKind::YControl
                        | GateKind::ZDetectControlReset
                        | GateKind::XDetectControlReset
                        | GateKind::YDetectControlReset => {
                            controls.add_control(bit);
                        }
                        GateKind::AntiControl | GateKind::XAntiControl | GateKind::YAntiControl => {
                            controls.add_anti_control(bit)
                        }
                        _ => {}
                    }
                }
                SimulationColumn {
                    slot: column.slot,
                    gates: column.gates,
                    controls,
                }
            })
            .collect();
        Self { columns }
    }

    pub(crate) fn columns(&self) -> &[SimulationColumn<'a>] {
        &self.columns
    }
}

pub(crate) fn external_basis_controls<'a>(
    gates: &[&'a PlacedGate],
    qubits: QubitCount,
) -> Vec<&'a PlacedGate> {
    let mut basis_controls: Vec<&PlacedGate> = gates
        .iter()
        .copied()
        .filter(|gate| {
            matches!(
                gate.kind,
                GateKind::XControl
                    | GateKind::XAntiControl
                    | GateKind::YControl
                    | GateKind::YAntiControl
            )
        })
        .filter(|control| !resizable_span_covers(gates, control.wire.as_usize(), qubits))
        .collect();
    basis_controls.sort_by_key(|gate| gate.wire);
    basis_controls
}

pub(crate) fn external_parity_controls<'a>(
    gates: &[&'a PlacedGate],
    qubits: QubitCount,
) -> Vec<&'a PlacedGate> {
    let mut parity_controls: Vec<&PlacedGate> = gates
        .iter()
        .copied()
        .filter(|gate| {
            matches!(
                gate.kind,
                GateKind::ZParityControl | GateKind::XParityControl | GateKind::YParityControl
            )
        })
        .filter(|parity| !resizable_span_covers(gates, parity.wire.as_usize(), qubits))
        .collect();
    parity_controls.sort_by_key(|gate| gate.wire);
    parity_controls
}

fn resizable_span_covers(gates: &[&PlacedGate], wire: usize, qubits: QubitCount) -> bool {
    gates.iter().any(|gate| {
        gate.kind.is_resizable_span()
            && gate.wire.as_usize() <= wire
            && wire
                < gate.wire.as_usize()
                    + gate
                        .span
                        .clamped_for(gate.kind, qubits.get() - gate.wire.as_usize())
                        .get()
    })
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ColumnAnalysis<'a> {
    columns: Vec<AnalyzedColumn<'a>>,
}

impl<'a> ColumnAnalysis<'a> {
    pub(crate) fn from_gates(
        placed_gates: &'a [PlacedGate],
        mut slot_for_gate: impl FnMut(&'a PlacedGate) -> Option<usize>,
    ) -> Self {
        let mut by_slot: BTreeMap<usize, Vec<&'a PlacedGate>> = BTreeMap::new();
        for gate in placed_gates {
            let Some(slot) = slot_for_gate(gate) else {
                continue;
            };
            by_slot.entry(slot).or_default().push(gate);
        }
        let columns = by_slot
            .into_iter()
            .map(|(slot, gates)| AnalyzedColumn { slot, gates })
            .collect();
        Self { columns }
    }

    pub(crate) fn columns(&self) -> &[AnalyzedColumn<'a>] {
        &self.columns
    }
}

#[cfg(test)]
mod tests {
    use super::external_parity_controls;
    use crate::app::{CircuitColumnIndex, GateId, PlacedGate, WireIndex};
    use crate::gates::{GateKind, GateSpan};
    use crate::qubit_count::QubitCount;

    fn placed(kind: GateKind, wire: usize, span: usize) -> PlacedGate {
        PlacedGate::new(
            GateId::from_u32(wire as u32 + 1),
            kind,
            CircuitColumnIndex::new(0),
            WireIndex::new(wire),
            GateSpan::try_new(span).expect("span is at least 1"),
            None,
        )
    }

    fn parity_wires(gates: &[PlacedGate]) -> Vec<usize> {
        let refs: Vec<&PlacedGate> = gates.iter().collect();
        external_parity_controls(&refs, QubitCount::try_new(8).expect("8 qubits"))
            .into_iter()
            .map(|gate| gate.wire.as_usize())
            .collect()
    }

    #[test]
    fn external_parity_controls_list_the_top_wire_first() {
        let gates = [
            placed(GateKind::ZParityControl, 3, 1),
            placed(GateKind::AntiControl, 4, 1),
            placed(GateKind::Control, 2, 1),
            placed(GateKind::XParityControl, 1, 1),
        ];
        assert_eq!(parity_wires(&gates), vec![1, 3]);
    }

    #[test]
    fn external_parity_controls_keep_either_basis() {
        let wires = [GateKind::ZParityControl, GateKind::XParityControl]
            .map(|kind| parity_wires(&[placed(kind, 1, 1)]));
        assert_eq!(wires, [vec![1], vec![1]]);
    }

    #[test]
    fn external_parity_controls_omit_wires_inside_a_resizable_span() {
        let gates = [
            placed(GateKind::ZParityControl, 2, 1),
            placed(GateKind::XParityControl, 3, 1),
            placed(GateKind::QftGate, 1, 2),
        ];
        assert_eq!(parity_wires(&gates), vec![3]);
    }

    #[test]
    fn external_parity_controls_are_empty_when_every_parity_is_covered() {
        let gates = [
            placed(GateKind::ZParityControl, 2, 1),
            placed(GateKind::XParityControl, 7, 1),
            placed(GateKind::QftGate, 1, 32),
        ];
        assert_eq!(parity_wires(&gates), Vec::<usize>::new());
    }
}
