use std::collections::HashMap;

use super::SimulationColumnAnalysis;
use crate::app::GateId;
use crate::gates::{FlagName, GateFlag};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FlagSources {
    sources: HashMap<GateId, FlagSource>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FlagSource {
    /// Single positive measurement: reuse its aux slot directly.
    Measurement(GateId),
    /// Negated or multi-literal conjunction: `(measurement_gate_id, expected_bit)`.
    Condition(Vec<(GateId, bool)>),
    /// Unset flag or contradictory conjunction (`a&!a`): never fires.
    NeverSet,
}

impl FlagSources {
    pub(crate) fn from_columns(analysis: &SimulationColumnAnalysis<'_>) -> Self {
        let mut latest: HashMap<&FlagName, GateId> = HashMap::new();
        let mut sources = HashMap::new();
        for column in analysis.columns() {
            for gate in column.gates() {
                if let Some(GateFlag::If(cond)) = &gate.flag {
                    let source = if cond.has_contradiction() {
                        FlagSource::NeverSet
                    } else if let Some(single) = cond.single_positive() {
                        latest
                            .get(single)
                            .map_or(FlagSource::NeverSet, |id| FlagSource::Measurement(*id))
                    } else {
                        let mut terms: Vec<(GateId, bool)> =
                            Vec::with_capacity(cond.literals().len());
                        let mut valid = true;
                        for lit in cond.literals() {
                            let Some(&meas_id) = latest.get(&lit.name) else {
                                valid = false;
                                break;
                            };
                            let expected = lit.expected_bit();
                            if let Some((_, prev_expected)) =
                                terms.iter().find(|(id, _)| *id == meas_id)
                            {
                                if *prev_expected != expected {
                                    valid = false;
                                    break;
                                }
                            } else {
                                terms.push((meas_id, expected));
                            }
                        }
                        if !valid || terms.is_empty() {
                            FlagSource::NeverSet
                        } else if let [(id, true)] = terms.as_slice() {
                            FlagSource::Measurement(*id)
                        } else {
                            FlagSource::Condition(terms)
                        }
                    };
                    sources.insert(gate.id, source);
                }
            }
            let mut measurements: Vec<_> = column
                .gates()
                .iter()
                .filter_map(|gate| match &gate.flag {
                    Some(GateFlag::Set(name)) => Some((gate.wire, name, gate.id)),
                    _ => None,
                })
                .collect();
            measurements.sort_by_key(|(wire, _, _)| *wire);
            for (_, name, id) in measurements {
                latest.insert(name, id);
            }
        }
        Self { sources }
    }

    pub(crate) fn source(&self, gate_id: GateId) -> Option<&FlagSource> {
        self.sources.get(&gate_id)
    }

    pub(crate) fn referenced_measurements(&self, gate_id: GateId) -> Vec<GateId> {
        match self.sources.get(&gate_id) {
            Some(FlagSource::Measurement(id)) => vec![*id],
            Some(FlagSource::Condition(terms)) => terms.iter().map(|(id, _)| *id).collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{CircuitColumnIndex, PlacedGate, WireIndex};
    use crate::gates::{FlagCondition, GateKind, GateSpan};
    use crate::qubit_count::QubitCount;

    fn gate(id: u32, kind: GateKind, column: usize, wire: usize, flag: &str) -> PlacedGate {
        let gate = PlacedGate::new(
            GateId::from_u32(id),
            kind,
            CircuitColumnIndex::new(column),
            WireIndex::new(wire),
            GateSpan::SINGLE,
            None,
        );
        let flag = if kind == GateKind::Measurement {
            let Some(name) = FlagName::parse(flag) else {
                return gate;
            };
            GateFlag::Set(name)
        } else {
            let Some(cond) = FlagCondition::parse(flag) else {
                return gate;
            };
            GateFlag::If(cond)
        };
        gate.with_flag(flag).expect("test flag fits its gate")
    }

    fn sources(gates: &[PlacedGate]) -> FlagSources {
        let qubits = QubitCount::try_new(3).expect("test qubit count is non-zero");
        FlagSources::from_columns(&SimulationColumnAnalysis::from_gates(gates, qubits))
    }

    #[test]
    fn conditional_gate_reads_an_earlier_measurement() {
        let gates = [
            gate(1, GateKind::Measurement, 0, 0, "a"),
            gate(2, GateKind::X, 1, 1, "a"),
        ];

        assert_eq!(
            sources(&gates).source(GateId::from_u32(2)),
            Some(&FlagSource::Measurement(GateId::from_u32(1)))
        );
    }

    #[test]
    fn multi_literal_and_negated_conditions_resolve_to_condition_terms() {
        let gates = [
            gate(1, GateKind::Measurement, 0, 0, "s0"),
            gate(2, GateKind::Measurement, 0, 1, "s1"),
            gate(3, GateKind::X, 1, 2, "s0&!s1"),
        ];

        assert_eq!(
            sources(&gates).source(GateId::from_u32(3)),
            Some(&FlagSource::Condition(vec![
                (GateId::from_u32(1), true),
                (GateId::from_u32(2), false),
            ]))
        );
    }

    #[test]
    fn unset_literal_or_contradiction_never_applies() {
        let gates = [
            gate(1, GateKind::Measurement, 0, 0, "s0"),
            gate(2, GateKind::X, 1, 1, "s0&!s1"),
            gate(3, GateKind::X, 1, 2, "s0&!s0"),
        ];
        let resolved = sources(&gates);
        assert_eq!(
            resolved.source(GateId::from_u32(2)),
            Some(&FlagSource::NeverSet)
        );
        assert_eq!(
            resolved.source(GateId::from_u32(3)),
            Some(&FlagSource::NeverSet)
        );
    }

    #[test]
    fn unset_flag_never_applies() {
        let gates = [gate(1, GateKind::X, 0, 0, "a")];

        assert_eq!(
            sources(&gates).source(GateId::from_u32(1)),
            Some(&FlagSource::NeverSet)
        );
    }

    #[test]
    fn same_column_measurement_does_not_feed_the_condition() {
        let gates = [
            gate(1, GateKind::Measurement, 0, 0, "a"),
            gate(2, GateKind::X, 0, 1, "a"),
        ];

        assert_eq!(
            sources(&gates).source(GateId::from_u32(2)),
            Some(&FlagSource::NeverSet)
        );
    }
}
