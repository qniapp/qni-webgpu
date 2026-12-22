import unittest

from qni_qiskit_backend.circuit import apply_columns_to_qiskit


class RecordingCircuit:
    def __init__(self):
        self.ops = []

    def h(self, wire):
        self.ops.append(("h", wire))

    def cx(self, control, target):
        self.ops.append(("cx", control, target))

    def rz(self, angle, wire):
        self.ops.append(("rz", round(angle, 6), wire))

    def crz(self, angle, control, target):
        self.ops.append(("crz", round(angle, 6), control, target))

    def x(self, wire):
        self.ops.append(("x", wire))


class RzzGateTest(unittest.TestCase):
    def test_rzz_pair_emits_cx_rz_cx(self):
        qc = RecordingCircuit()
        apply_columns_to_qiskit(qc, [["Rzz(π/2)", "Rzz(π/2)"]], 2)
        self.assertEqual(
            qc.ops,
            [("cx", 0, 1), ("rz", round(3.141592653589793 / 2, 6), 1), ("cx", 0, 1)],
        )

    def test_lone_rzz_emits_nothing(self):
        qc = RecordingCircuit()
        apply_columns_to_qiskit(qc, [["Rzz(π/2)", 1]], 2)
        self.assertEqual(qc.ops, [])

    def test_three_qubit_rzz_emits_parity_ladder(self):
        qc = RecordingCircuit()
        apply_columns_to_qiskit(qc, [["Rzz(π/2)", "Rzz(π/2)", "Rzz(π/2)"]], 3)
        self.assertEqual(
            qc.ops,
            [
                ("cx", 0, 2),
                ("cx", 1, 2),
                ("rz", round(3.141592653589793 / 2, 6), 2),
                ("cx", 1, 2),
                ("cx", 0, 2),
            ],
        )

    def test_rzz_statevector_with_qiskit(self):
        try:
            from qiskit import QuantumCircuit
            from qiskit.quantum_info import Statevector
        except ImportError:
            self.skipTest("qiskit is not installed")

        cols = [
            ["H", "H", "H", "H"],
            ["Rzz(3π/4)", "Rzz(3π/4)", 1, 1],
            [1, "Rzz(3π/4)", "Rzz(3π/4)", 1],
            [1, 1, "Rzz(3π/4)", "Rzz(3π/4)"],
            ["Rzz(3π/4)", 1, 1, "Rzz(3π/4)"],
            ["Rx(π/4)", "Rx(π/4)", "Rx(π/4)", "Rx(π/4)"],
        ]
        qc = QuantumCircuit(4)
        apply_columns_to_qiskit(qc, cols, 4)
        probs = Statevector.from_instruction(qc).probabilities_dict()
        cut_q0_q1 = sum(p for bits, p in probs.items() if bits[-1] != bits[-2])
        opt_prob = probs.get("0101", 0.0) + probs.get("1010", 0.0)
        self.assertAlmostEqual(cut_q0_q1, 0.75, places=6)
        self.assertAlmostEqual(opt_prob, 0.53125, places=6)


if __name__ == "__main__":
    unittest.main()
