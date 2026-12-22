import unittest

from qiskit import QuantumCircuit
from qiskit.quantum_info import Statevector

from qni_qiskit_backend.circuit import apply_columns_to_qiskit


def statevector_probs(cols, qubits):
    qc = QuantumCircuit(qubits)
    apply_columns_to_qiskit(qc, cols, qubits)
    return Statevector.from_instruction(qc).probabilities_dict()


class RzzGateTest(unittest.TestCase):
    def test_rzz_pair_matches_cnot_rz_cnot_on_4qubit_qaoa_ring(self):
        cols = [
            ["H", "H", "H", "H"],
            ["Rzz(3π/4)", "Rzz(3π/4)", 1, 1],
            [1, "Rzz(3π/4)", "Rzz(3π/4)", 1],
            [1, 1, "Rzz(3π/4)", "Rzz(3π/4)"],
            ["Rzz(3π/4)", 1, 1, "Rzz(3π/4)"],
            ["Rx(π/4)", "Rx(π/4)", "Rx(π/4)", "Rx(π/4)"],
        ]
        probs = statevector_probs(cols, qubits=4)
        cut_q0_q1 = sum(p for bits, p in probs.items() if bits[-1] != bits[-2])
        opt_prob = probs.get("0101", 0.0) + probs.get("1010", 0.0)
        self.assertAlmostEqual(cut_q0_q1, 0.75, places=6)
        self.assertAlmostEqual(opt_prob, 0.53125, places=6)

    def test_lone_rzz_is_noop(self):
        cols = [["H", "H"], ["Rzz(π/2)", 1], ["H", "H"]]
        probs = statevector_probs(cols, qubits=2)
        self.assertAlmostEqual(probs.get("00", 0.0), 1.0, places=6)

    def test_controlled_rzz_applies_only_when_control_is_one(self):
        cols_off = [
            ["|0>", "H", "H"],
            ["•", "Rzz(π)", "Rzz(π)"],
            [1, "H", "H"],
        ]
        probs_off = statevector_probs(cols_off, qubits=3)
        self.assertAlmostEqual(probs_off.get("000", 0.0), 1.0, places=6)

        cols_on = [
            ["|1>", "H", "H"],
            ["•", "Rzz(π)", "Rzz(π)"],
            [1, "H", "H"],
        ]
        probs_on = statevector_probs(cols_on, qubits=3)
        self.assertAlmostEqual(probs_on.get("111", 0.0), 1.0, places=6)


if __name__ == "__main__":
    unittest.main()
