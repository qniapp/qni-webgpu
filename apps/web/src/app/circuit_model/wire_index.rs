use crate::qubit_bit::QubitBit;
use crate::qubit_count::QubitCount;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub(crate) struct WireIndex {
    value: usize,
}

impl WireIndex {
    pub(crate) const ZERO: Self = Self { value: 0 };

    pub(crate) const fn new(value: usize) -> Self {
        Self { value }
    }

    pub(crate) const fn as_usize(self) -> usize {
        self.value
    }

    pub(crate) fn is_within(self, qubits: QubitCount) -> bool {
        self.value < qubits.get()
    }

    pub(crate) fn to_qubit_bit(self, qubits: QubitCount) -> Option<QubitBit> {
        let qubits = qubits.get();
        (self.value < qubits).then(|| QubitBit::new(self.value as u32))
    }

    pub(crate) fn offset(self, delta: usize) -> Self {
        Self::new(self.value + delta)
    }
}

#[cfg(test)]
mod tests {
    use super::WireIndex;
    use crate::qubit_bit::QubitBit;
    use crate::qubit_count::QubitCount;

    fn qubits(value: usize) -> QubitCount {
        QubitCount::try_new(value).expect("test qubit count must be non-zero")
    }

    #[test]
    fn zero_is_top_wire() {
        assert_eq!(WireIndex::ZERO.as_usize(), 0);
    }

    #[test]
    fn new_keeps_value() {
        assert_eq!(WireIndex::new(2).as_usize(), 2);
    }

    #[test]
    fn equal_wires_compare_by_value() {
        assert_eq!(WireIndex::new(1), WireIndex::new(1));
    }

    #[test]
    fn different_wires_are_not_equal() {
        assert_ne!(WireIndex::new(1), WireIndex::new(2));
    }

    #[test]
    fn wire_order_matches_numeric_order() {
        assert!(WireIndex::new(1) < WireIndex::new(2));
    }

    #[test]
    fn top_wire_maps_to_least_significant_bit() {
        assert_eq!(
            WireIndex::ZERO.to_qubit_bit(qubits(3)),
            Some(QubitBit::new(0))
        );
    }

    #[test]
    fn bottom_wire_maps_to_most_significant_bit() {
        assert_eq!(
            WireIndex::new(2).to_qubit_bit(qubits(3)),
            Some(QubitBit::new(2))
        );
    }

    #[test]
    fn out_of_range_wire_has_no_bit() {
        assert_eq!(WireIndex::new(3).to_qubit_bit(qubits(3)), None);
    }

    #[test]
    fn out_of_range_wire_is_not_within() {
        assert!(!WireIndex::new(3).is_within(qubits(3)));
    }

    #[test]
    fn offset_moves_down() {
        assert_eq!(WireIndex::ZERO.offset(2).as_usize(), 2);
    }
}
