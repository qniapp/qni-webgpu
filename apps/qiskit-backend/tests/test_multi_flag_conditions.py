import contextlib
import unittest

from qni_qiskit_backend.circuit import CircuitBuildError, apply_columns_to_qiskit


class RecordingCircuit:
    def __init__(self):
        self.ops = []
        self._conds = []

    def x(self, wire):
        self.ops.append(("x", wire, tuple(self._conds)))

    def cx(self, control, target):
        self.ops.append(("cx", control, target, tuple(self._conds)))

    def measure(self, wire, clbit):
        self.ops.append(("measure", wire, clbit))

    @contextlib.contextmanager
    def if_test(self, cond):
        self._conds.append(cond)
        try:
            yield
        finally:
            self._conds.pop()


class MultiFlagConditionTest(unittest.TestCase):
    def test_conjunction_and_negation_nest_if_test(self):
        qc = RecordingCircuit()
        apply_columns_to_qiskit(
            qc,
            [
                ["Measure>s0", "Measure>s1", 1],
                [1, 1, "X<s0&!s1"],
            ],
            3,
        )
        x_ops = [op for op in qc.ops if op[0] == "x"]
        self.assertEqual(x_ops, [("x", 2, (("flag_0", 1), ("flag_1", 0)))])

    def test_contradiction_or_unset_flag_is_omitted(self):
        qc = RecordingCircuit()
        apply_columns_to_qiskit(
            qc,
            [
                ["Measure>s0", 1, 1],
                [1, "X<s0&!s0", "X<s0&!s1"],
            ],
            3,
        )
        self.assertEqual([op for op in qc.ops if op[0] == "x"], [])

    def test_malformed_condition_raises(self):
        qc = RecordingCircuit()
        with self.assertRaises(CircuitBuildError):
            apply_columns_to_qiskit(qc, [["X<s0&&s1"]], 1)

    def test_five_qubit_bitflip_qec_dynamic_circuit_on_qiskit_aer(self):
        try:
            from qiskit import QuantumCircuit
            from qiskit_aer import AerSimulator
        except ImportError:
            self.skipTest("qiskit / qiskit_aer not installed")

        # 3-qubit repetition code + 2 syndrome ancillas:
        # Prepare |1> on q0, encode to |111>, inject X error on q1 (syndrome s0=1, s1=1),
        # measure syndromes into s0 & s1, apply dynamic conditional corrections, decode.
        cols = [
            ["X", 1, 1, 1, 1],
            ["•", "X", "X", 1, 1],
            [1, "X", 1, 1, 1],  # bit-flip error on q1
            ["•", 1, 1, "X", 1],
            [1, "•", 1, "X", "X"],
            [1, 1, "•", 1, "X"],
            [1, 1, 1, "Measure>s0", "Measure>s1"],
            ["X<s0&!s1", "X<s0&s1", "X<!s0&s1", 1, 1],
            ["•", "X", "X", 1, 1],
        ]
        qc = QuantumCircuit(5, 5)
        apply_columns_to_qiskit(qc, cols, 5)
        qc.measure(0, 0)
        sim = AerSimulator()
        counts = sim.run(qc, shots=32).result().get_counts()
        # Every shot must recover q0 == 1 (rightmost bit of the first classical register)
        for bitstring in counts:
            main_reg = bitstring.split()[-1]
            self.assertEqual(main_reg[-1], "1", f"expected q0=1 recovered, got {counts}")


if __name__ == "__main__":
    unittest.main()
