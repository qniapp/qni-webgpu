from __future__ import annotations

import ast
import contextlib
import math
import re
from dataclasses import dataclass, field
from typing import Any, Callable

CONTROL_TOKENS = {"•", "●", "control", "Control"}
ANTI_CONTROL_TOKENS = {"◦", "○", "anti", "Anti"}
X_CONTROL_TOKENS = {"•x", "⊖"}
X_ANTI_CONTROL_TOKENS = {"◦x", "⊕"}
Y_CONTROL_TOKENS = {"•y", "(/)"}
Y_ANTI_CONTROL_TOKENS = {"◦y", "⊗"}
BASIS_CONTROL_TOKENS = (
    X_CONTROL_TOKENS
    | X_ANTI_CONTROL_TOKENS
    | Y_CONTROL_TOKENS
    | Y_ANTI_CONTROL_TOKENS
)
EMPTY_TOKENS = {None, 1, "1", ""}
AMPLITUDE_DISPLAY_RE = re.compile(r"^Amps(?:[1-9]|1[0-6])$")
PROBABILITY_DISPLAY_RE = re.compile(r"^Probability(?:[1-9]|1[0-6])?$")
DENSITY_DISPLAY_RE = re.compile(r"^Density(?:[1-8])?$")
SAMPLE_DISPLAY_MAX_SPAN = 8
SAMPLE_DISPLAY_RE = re.compile(r"^Sample([1-9][0-9]?)$")
DISPLAY_TOKENS = {"Bloch"}
POSTSELECTION_TOKENS = {"|0⟩⟨0|", "|1⟩⟨1|", "|+⟩⟨+|", "|-⟩⟨-|", "|i⟩⟨i|", "|-i⟩⟨-i|"}

class CircuitBuildError(ValueError):
    pass

def token_text(token: Any) -> str | None:
    if token in EMPTY_TOKENS:
        return None
    return str(token)

def parse_angle(expr: str | None, default: float = math.pi / 2) -> float:
    if expr is None:
        return default
    if not expr.strip():
        raise CircuitBuildError("unsupported angle expression")
    normalized = normalize_angle_expr(expr)
    try:
        tree = ast.parse(normalized, mode="eval")
    except SyntaxError as exc:
        raise CircuitBuildError("unsupported angle expression") from exc
    return float(_eval_angle_node(tree.body))

def normalize_angle_expr(expr: str) -> str:
    normalized = expr.strip().replace("_", "/").replace("π", "pi")
    return re.sub(r"(?<=\d)pi\b", "*pi", normalized)

def _eval_angle_node(node: ast.AST) -> float:
    if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
        return float(node.value)
    if isinstance(node, ast.Name) and node.id == "pi":
        return math.pi
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -_eval_angle_node(node.operand)
    if isinstance(node, ast.BinOp):
        left = _eval_angle_node(node.left)
        right = _eval_angle_node(node.right)
        if isinstance(node.op, ast.Add):
            return left + right
        if isinstance(node.op, ast.Sub):
            return left - right
        if isinstance(node.op, ast.Mult):
            return left * right
        if isinstance(node.op, ast.Div):
            if right == 0:
                raise CircuitBuildError("unsupported angle expression")
            return left / right
    raise CircuitBuildError("unsupported angle expression")

def split_parametric(token: str) -> tuple[str, str | None]:
    match = re.fullmatch(r"([^()]+)(?:\((.*)\))?", token)
    if not match:
        return token, None
    base, angle = match.groups()
    return base, angle.replace("_", "/") if angle is not None else None

BasisTracker = list[int | None]
IFABLE_TOKENS = {"H", "X", "Y", "Z", "√X", "X^½", "√X†", "X^-½", "√Y", "Y^½", "√Y†", "Y^-½", "X^¼", "X^-¼", "Y^¼", "Y^-¼", "S", "S†", "T", "T†"}

@dataclass
class MeasurementFlags:
    sources: dict[str, Any] = field(default_factory=dict)
    writes: int = 0

    def measure(self, qc: Any, wire: int, name: str) -> None:
        if is_real_qiskit_circuit(qc):
            from qiskit import ClassicalRegister

            register = ClassicalRegister(1, f"flag_{self.writes}")
            qc.add_register(register)
            bit = register[0]
        else:
            bit = f"flag_{self.writes}"
        self.writes += 1
        qc.measure(wire, bit)
        self.sources[name] = bit

def _valid_flag_name(raw: str) -> str | None:
    name = raw.strip()
    if not name or any(ch.isspace() or ch in "&!¬<>" for ch in name):
        return None
    return name

def parse_flag_condition(raw: str) -> tuple[tuple[str, bool], ...]:
    parts = raw.strip().split("&")
    literals: list[tuple[str, bool]] = []
    for part in parts:
        token = part.strip()
        negated = False
        if token.startswith("!") or token.startswith("¬"):
            negated = True
            token = token[1:]
        name = _valid_flag_name(token)
        if name is None:
            raise CircuitBuildError(f"invalid flag condition: {raw}")
        lit = (name, not negated)
        if lit not in literals:
            literals.append(lit)
    if not literals:
        raise CircuitBuildError(f"invalid flag condition: {raw}")
    return tuple(literals)

def split_flag_token(
    token: str,
) -> tuple[str, str | None, tuple[tuple[str, bool], ...] | None]:
    if token.startswith("Measure>"):
        raw = token.removeprefix("Measure>")
        if not raw.strip():
            return "Measure", None, None
        name = _valid_flag_name(raw)
        if name is None:
            raise CircuitBuildError(f"invalid flag name: {token}")
        return "Measure", name, None
    if "<" in token:
        base, raw_cond = token.split("<", 1)
        if base not in IFABLE_TOKENS:
            raise CircuitBuildError(f"unsupported gate token: {token}")
        if not raw_cond.strip():
            return base, None, None
        return base, None, parse_flag_condition(raw_cond)
    return token, None, None

@dataclass(frozen=True)
class QftSpec:
    span: int
    dagger: bool

@dataclass(frozen=True)
class ArithmeticSpec:
    span: int
    decrement: bool

@dataclass(frozen=True)
class ReverseSpec:
    span: int

@dataclass(frozen=True)
class PhaseGradientSpec:
    span: int

def apply_columns_to_qiskit(qc: Any, columns: list[list[Any]], qubits: int) -> None:
    basis = initial_basis_tracker(qubits)
    flags = MeasurementFlags()
    for column in columns:
        apply_column_to_qiskit(qc, column, qubits, basis, flag_sources=flags)

def initial_basis_tracker(qubits: int) -> BasisTracker:
    return [0 for _ in range(qubits)]

def apply_column_to_qiskit(
    qc: Any,
    column: list[Any],
    qubits: int,
    basis: BasisTracker,
    *,
    save_displays: Callable[[], None] | None = None,
    flag_sources: MeasurementFlags | None = None,
) -> None:
    flags = flag_sources if flag_sources is not None else MeasurementFlags()
    measurement_names: dict[int, str] = {}
    conditions: dict[int, str] = {}
    controls: list[int] = []
    anti_controls: list[int] = []
    swap_wires: list[int] = []
    rzz_targets: list[tuple[int, str, float]] = []
    measurement_wires: list[int] = []
    detector_targets: list[tuple[int, str]] = []
    detect_control_reset_wires: list[tuple[int, str]] = []
    parity_targets = column_parity_targets(column, qubits)
    has_readonly_display = False
    deferred: list[tuple[int, str]] = []
    for wire, raw in enumerate(column):
        token = token_text(raw)
        if token is None:
            continue
        token, write_name, condition_name = split_flag_token(token)
        if write_name is not None:
            measurement_names[wire] = write_name
        if condition_name is not None:
            conditions[wire] = condition_name
        if token in {"ZDetectControlReset", "XDetectControlReset", "YDetectControlReset"}:
            if wire >= qubits:
                raise CircuitBuildError(f"{token} references a wire beyond qubits")
            detect_control_reset_wires.append((wire, token))
            controls.append(wire)
            continue
        if token in {"zpar", "xpar", "ypar"}:
            continue
        if token in CONTROL_TOKENS or token in X_CONTROL_TOKENS or token in Y_CONTROL_TOKENS:
            controls.append(wire)
            continue
        if (
            token in ANTI_CONTROL_TOKENS
            or token in X_ANTI_CONTROL_TOKENS
            or token in Y_ANTI_CONTROL_TOKENS
        ):
            anti_controls.append(wire)
            continue
        if token == "Swap":
            swap_wires.append(wire)
            continue
        base_token, angle_expr = split_parametric(token)
        if base_token in {"Rxx", "Ryy", "Rzz"}:
            if wire >= qubits:
                raise CircuitBuildError(f"{base_token} references a wire beyond qubits")
            rzz_targets.append((wire, base_token, parse_angle(angle_expr)))
            continue
        if token == "…":
            continue
        if token in {"XDetector", "YDetector"}:
            if wire >= qubits:
                raise CircuitBuildError("detector references a wire beyond qubits")
            detector_targets.append((wire, token))
            continue
        if token == "Measure":
            measurement_wires.append(wire)
            continue
        if is_readonly_display_token(token):
            has_readonly_display = True
            continue
        deferred.append((wire, token))
    if parity_targets:
        controls.append(parity_targets[0][0])
    for wire, token in deferred:
        spec = parse_resizable_token(split_parametric(token)[0])
        if spec is not None and any(
            wire <= detector < wire + spec.span
            for detector, _ in detect_control_reset_wires
        ):
            name = "QFT" if isinstance(spec, QftSpec) else "arithmetic"
            raise CircuitBuildError(f"{name} span overlaps a ZDetectControlReset wire")
    for wire, dcr_token in detect_control_reset_wires:
        if dcr_token == "XDetectControlReset":
            qc.h(wire)
        elif dcr_token == "YDetectControlReset":
            qc.sdg(wire)
            qc.h(wire)
        qc.measure(wire, wire)
    basis_targets = column_basis_controls(column, qubits)
    parity_setup: list[tuple[str, int, int | None]] = []
    parity_uncompute: list[tuple[str, int, int | None]] = []
    for wire, token in basis_targets:
        if token in X_CONTROL_TOKENS or token in X_ANTI_CONTROL_TOKENS:
            parity_setup.append(("h", wire, None))
            parity_uncompute.append(("h", wire, None))
        elif token in Y_CONTROL_TOKENS or token in Y_ANTI_CONTROL_TOKENS:
            parity_setup.append(("sdg", wire, None))
            parity_setup.append(("h", wire, None))
            parity_uncompute.append(("s", wire, None))
            parity_uncompute.append(("h", wire, None))
    for wire, token in parity_targets:
        if token == "xpar":
            parity_setup.append(("h", wire, None))
            parity_uncompute.append(("h", wire, None))
        elif token == "ypar":
            parity_setup.append(("sdg", wire, None))
            parity_setup.append(("h", wire, None))
            parity_uncompute.append(("s", wire, None))
            parity_uncompute.append(("h", wire, None))
    if parity_targets:
        anchor = parity_targets[0][0]
        for wire, _ in parity_targets[1:]:
            parity_setup.append(("cx", wire, anchor))
            parity_uncompute.append(("cx", wire, anchor))
    for operation, wire, target in parity_setup:
        apply_parity_step(qc, basis, operation, wire, target)
    for wire, token in detector_targets:
        if token == "YDetector":
            qc.sdg(wire)
        qc.h(wire)
    apply_swap(qc, swap_wires, controls, anti_controls, basis)
    apply_rzz_groups(qc, rzz_targets, controls, anti_controls, qubits, basis)
    operations = group_same_angle_phases(deferred)
    operations.sort(key=lambda op: parse_resizable_token(split_parametric(op[1])[0]) is not None)
    for wire, token, partners in operations:
        if wire not in conditions:
            apply_gate(qc, wire, token, controls + partners, anti_controls, qubits, basis)
            continue
        resolved_terms: list[tuple[Any, int]] = []
        valid = True
        for flag_name, expected in conditions[wire]:
            bit = flags.sources.get(flag_name)
            if bit is None:
                valid = False
                break
            expected_int = 1 if expected else 0
            conflict = any(b == bit and val != expected_int for b, val in resolved_terms)
            if conflict:
                valid = False
                break
            if (bit, expected_int) not in resolved_terms:
                resolved_terms.append((bit, expected_int))
        if not valid or not resolved_terms:
            continue
        branch_basis = basis[:]
        with contextlib.ExitStack() as stack:
            for bit, expected_int in resolved_terms:
                stack.enter_context(qc.if_test((bit, expected_int)))
            apply_gate(qc, wire, token, controls + partners, anti_controls, qubits, branch_basis)
        basis[:] = [before if before == after else None
                    for before, after in zip(basis, branch_basis)]
    apply_control_only_z(
        qc,
        controls,
        basis,
        has_column_content=bool(
            deferred
            or parity_targets
            or swap_wires
            or rzz_targets
            or measurement_wires
            or detector_targets
            or detect_control_reset_wires
            or has_readonly_display
        ),
    )
    detector_wires = {wire for wire, _ in detector_targets}
    for wire in sorted(measurement_wires + list(detector_wires)):
        if wire in detector_wires:
            apply_detector_measurement(qc, wire, controls, anti_controls)
            if not any(basis[c] == 0 for c in controls) and not any(
                basis[c] == 1 for c in anti_controls
            ):
                basis[wire] = None
        else:
            qc.measure(wire, wire)
            if wire in measurement_names:
                flags.measure(qc, wire, measurement_names[wire])
    for wire, token in reversed(detector_targets):
        qc.h(wire)
        if token == "YDetector":
            qc.s(wire)
    if save_displays is not None:
        save_displays()
    for wire, dcr_token in detect_control_reset_wires:
        qc.reset(wire)
        if dcr_token == "XDetectControlReset":
            qc.h(wire)
            basis[wire] = None
        elif dcr_token == "YDetectControlReset":
            qc.h(wire)
            qc.s(wire)
            basis[wire] = None
        else:
            basis[wire] = 0
    for operation, wire, target in reversed(parity_uncompute):
        apply_parity_step(qc, basis, operation, wire, target)

def column_basis_controls(column: list[Any], qubits: int) -> list[tuple[int, str]]:
    spans: list[tuple[int, int]] = []
    basis_controls: list[tuple[int, str]] = []
    for wire, raw in enumerate(column):
        token = token_text(raw)
        if token is None:
            continue
        if token in BASIS_CONTROL_TOKENS:
            if wire >= qubits:
                raise CircuitBuildError("basis control references a wire beyond qubits")
            basis_controls.append((wire, token))
        spec = parse_resizable_token(split_parametric(token)[0])
        if spec is not None:
            span = spec.span
        elif is_readonly_display_token(token) and token != "Bloch":
            suffix = re.search(r"\d+$", token)
            span = int(suffix.group()) if suffix else 1
        else:
            continue
        spans.append((wire, min(wire + span, qubits)))
    return [(wire, token) for wire, token in basis_controls
            if not any(start <= wire < end for start, end in spans)]

def column_parity_targets(column: list[Any], qubits: int) -> list[tuple[int, str]]:
    spans: list[tuple[int, int]] = []
    parity: list[tuple[int, str]] = []
    for wire, raw in enumerate(column):
        token = token_text(raw)
        if token is None:
            continue
        if token in {"zpar", "xpar", "ypar"}:
            if wire >= qubits:
                raise CircuitBuildError("parity control references a wire beyond qubits")
            parity.append((wire, token))
        spec = parse_resizable_token(split_parametric(token)[0])
        if spec is not None:
            span = spec.span
        elif is_readonly_display_token(token) and token != "Bloch":
            suffix = re.search(r"\d+$", token)
            span = int(suffix.group()) if suffix else 1
        else:
            continue
        spans.append((wire, min(wire + span, qubits)))
    return [(wire, token) for wire, token in parity
            if not any(start <= wire < end for start, end in spans)]

def apply_parity_step(
    qc: Any, basis: BasisTracker, operation: str, wire: int, target: int | None
) -> None:
    if operation == "h":
        qc.h(wire)
        basis[wire] = None
    elif operation == "sdg":
        qc.sdg(wire)
    elif operation == "s":
        qc.s(wire)
    else:
        assert target is not None
        qc.cx(wire, target)
        track_controlled_gate(basis, [wire], [], target, "X")

def apply_detector_measurement(
    qc: Any, target: int, controls: list[int], anti_controls: list[int]
) -> None:
    if not controls and not anti_controls:
        qc.measure(target, target)
        return
    use_auxiliary = 1 + len(controls) + len(anti_controls) > 8
    if not is_real_qiskit_circuit(qc):
        operation = "detector_projector_aux" if use_auxiliary else "detector_projector"
        qc.append((operation, target, list(controls), list(anti_controls)))
        return
    if use_auxiliary:
        auxiliary = shared_projector_auxiliary(qc)
        for wire in anti_controls:
            qc.x(wire)
        qc.mcx(controls + anti_controls + [target], auxiliary[0])
        qc.reset(auxiliary[0])
        for wire in reversed(anti_controls):
            qc.x(wire)
        return
    import numpy as np
    from qiskit.quantum_info import Kraus

    qargs = [target] + controls + anti_controls
    dimension = 1 << len(qargs)
    click_index = (1 << (1 + len(controls))) - 1
    projector = np.zeros((dimension, dimension), dtype=complex)
    projector[click_index, click_index] = 1
    qc.append(Kraus([projector, np.eye(dimension) - projector]), qargs)

def postselection_registers(qc: Any) -> list[Any]:
    return [register for register in getattr(qc, "cregs", ())
            if register.name.startswith("postselect_")]

def shared_projector_auxiliary(qc: Any) -> Any:
    from qiskit import QuantumRegister

    auxiliary = next((r for r in qc.qregs if r.name == "postselection_aux"), None)
    if auxiliary is None:
        auxiliary = QuantumRegister(1, "postselection_aux")
        qc.add_register(auxiliary)
    return auxiliary

def apply_postselection(
    qc: Any, target: int, token: str, controls: list[int], anti_controls: list[int]
) -> None:
    if not is_real_qiskit_circuit(qc):
        qc.append(("postselect", target, token, list(controls), list(anti_controls)))
        return
    from qiskit import ClassicalRegister

    auxiliary = shared_projector_auxiliary(qc)
    bit = ClassicalRegister(1, f"postselect_{len(postselection_registers(qc))}")
    qc.add_register(bit)
    x_basis = token in {"|+⟩⟨+|", "|-⟩⟨-|"}
    y_basis = token in {"|i⟩⟨i|", "|-i⟩⟨-i|"}
    keep_one = token in {"|1⟩⟨1|", "|-⟩⟨-|", "|-i⟩⟨-i|"}
    if x_basis:
        qc.h(target)
    elif y_basis:
        qc.sdg(target)
        qc.h(target)
    for wire in anti_controls:
        qc.x(wire)
    if keep_one:
        qc.x(target)
    qc.mcx(controls + anti_controls + [target], auxiliary[0])
    if keep_one:
        qc.x(target)
    for wire in reversed(anti_controls):
        qc.x(wire)
    qc.measure(auxiliary[0], bit[0])
    qc.reset(auxiliary[0])
    if x_basis:
        qc.h(target)
    elif y_basis:
        qc.h(target)
        qc.s(target)

def group_same_angle_phases(
    deferred: list[tuple[int, str]],
) -> list[tuple[int, str, list[int]]]:
    """Fold same-angle `P` gates of one column into one multi-controlled phase.

    Mirrors the WebGPU `PhaseGroupKey`: the top-most `P` of each angle keeps
    the phase and the other wires join its controls (qni CPHASE / CCPHASE).
    A bare `P` takes the π/2 default, so it groups with `P(π_2)`.
    """
    phase_groups: dict[float, list[int]] = {}
    for wire, token in deferred:
        base, angle = split_parametric(token)
        if base.upper() == "P":
            phase_groups.setdefault(parse_angle(angle), []).append(wire)
    folded: list[tuple[int, str, list[int]]] = []
    for wire, token in deferred:
        base, angle = split_parametric(token)
        if base.upper() != "P":
            folded.append((wire, token, []))
            continue
        target, *partners = phase_groups[parse_angle(angle)]
        if wire == target:
            folded.append((wire, token, partners))
    return folded

def is_sample_display(token: str) -> bool:
    match = SAMPLE_DISPLAY_RE.fullmatch(token)
    return match is not None and int(match.group(1)) <= SAMPLE_DISPLAY_MAX_SPAN

def is_readonly_display_token(token: str) -> bool:
    return (
        token in DISPLAY_TOKENS
        or bool(AMPLITUDE_DISPLAY_RE.fullmatch(token))
        or bool(PROBABILITY_DISPLAY_RE.fullmatch(token))
        or bool(DENSITY_DISPLAY_RE.fullmatch(token))
        or is_sample_display(token)
    )

def apply_gate(
    qc: Any,
    wire: int,
    token: str,
    controls: list[int],
    anti_controls: list[int],
    qubits: int,
    basis: BasisTracker,
) -> None:
    if wire >= qubits:
        raise CircuitBuildError("gate references a wire beyond qubits")
    base, angle = split_parametric(token)
    upper = base.upper()
    spec = parse_resizable_token(base)
    if spec is not None:
        external_controls, external_anti_controls = resizable_external_controls(
            wire, spec.span, controls, anti_controls
        )
        if isinstance(spec, ArithmeticSpec):
            if angle is not None:
                raise CircuitBuildError(f"unsupported gate token: {token}")
            apply_arithmetic(qc, wire, spec, qubits, external_controls, external_anti_controls)
        elif isinstance(spec, ReverseSpec):
            if angle is not None:
                raise CircuitBuildError(f"unsupported gate token: {token}")
            if wire + spec.span > qubits:
                raise CircuitBuildError("reverse span references a wire beyond qubits")
            apply_qft_swaps(qc, wire, spec.span, external_controls, external_anti_controls)
        elif isinstance(spec, PhaseGradientSpec):
            if angle is not None:
                raise CircuitBuildError(f"unsupported gate token: {token}")
            if wire + spec.span > qubits:
                raise CircuitBuildError("phase gradient span references a wire beyond qubits")
            for offset in range(spec.span):
                phase = math.pi / (1 << (spec.span - offset))
                if external_controls or external_anti_controls:
                    apply_controlled_phase(
                        qc, phase, wire + offset, external_controls, external_anti_controls
                    )
                else:
                    qc.p(phase, wire + offset)
        else:
            apply_qft(qc, wire, spec, qubits, external_controls, external_anti_controls)
        track_resizable(basis, external_controls, external_anti_controls, wire, spec.span)
        return
    if base in POSTSELECTION_TOKENS:
        apply_postselection(qc, wire, base, controls, anti_controls)
        if any(basis[c] == 0 for c in controls) or any(basis[c] == 1 for c in anti_controls):
            return
        if not controls and not anti_controls and base in {"|0⟩⟨0|", "|1⟩⟨1|"}:
            basis[wire] = int(base == "|1⟩⟨1|")
        else:
            basis[wire] = None
        return
    if (controls or anti_controls) and base in {"|0>", "|1>"}:
        apply_controlled_write(
            qc,
            basis,
            wire,
            target=0 if base == "|0>" else 1,
            controls=controls,
            anti_controls=anti_controls,
        )
        return
    if base in EQUATORIAL_WRITE_GATES:
        apply_equatorial_write(qc, basis, wire, base, controls, anti_controls)
        return
    if controls or anti_controls:
        apply_controlled_gate(qc, wire, base, angle, controls, anti_controls)
        track_controlled_gate(basis, controls, anti_controls, wire, base)
        return

    if upper == "H":
        qc.h(wire)
        basis[wire] = None
    elif upper == "X":
        qc.x(wire)
        track_basis_flip(basis, wire)
    elif upper == "Y":
        qc.y(wire)
        track_basis_flip(basis, wire)
    elif upper == "Z":
        qc.z(wire)
    elif is_sqrt_x_token(base):
        qc.sx(wire)
        basis[wire] = None
    elif is_sqrt_x_dagger_token(base):
        qc.sxdg(wire)
        basis[wire] = None
    elif is_sqrt_y_token(base):
        qc.sdg(wire)
        qc.sx(wire)
        qc.s(wire)
        basis[wire] = None
    elif is_sqrt_y_dagger_token(base):
        qc.sdg(wire)
        qc.sxdg(wire)
        qc.s(wire)
        basis[wire] = None
    elif base == "X^¼":
        qc.h(wire)
        qc.t(wire)
        qc.h(wire)
        basis[wire] = None
    elif base == "X^-¼":
        qc.h(wire)
        qc.tdg(wire)
        qc.h(wire)
        basis[wire] = None
    elif base == "Y^¼":
        qc.sdg(wire)
        qc.h(wire)
        qc.t(wire)
        qc.h(wire)
        qc.s(wire)
        basis[wire] = None
    elif base == "Y^-¼":
        qc.sdg(wire)
        qc.h(wire)
        qc.tdg(wire)
        qc.h(wire)
        qc.s(wire)
        basis[wire] = None
    elif upper == "S":
        qc.s(wire)
    elif upper in {"S†", "SDG"}:
        qc.sdg(wire)
    elif upper == "T":
        qc.t(wire)
    elif upper in {"T†", "TDG"}:
        qc.tdg(wire)
    elif upper == "P":
        qc.p(parse_angle(angle), wire)
    elif upper == "RX":
        qc.rx(parse_angle(angle), wire)
        basis[wire] = None
    elif upper == "RY":
        qc.ry(parse_angle(angle), wire)
        basis[wire] = None
    elif upper == "RZ":
        qc.rz(parse_angle(angle), wire)
    elif base == "|0>":
        apply_write0(qc, basis, wire)
    elif base == "|1>":
        apply_write1(qc, basis, wire)
    else:
        raise CircuitBuildError(f"unsupported gate token: {token}")

def apply_swap(
    qc: Any,
    swap_wires: list[int],
    controls: list[int],
    anti_controls: list[int],
    basis: BasisTracker,
) -> None:
    if len(swap_wires) != 2:
        return
    first, second = swap_wires
    if controls or anti_controls:
        apply_controlled_swap(qc, first, second, controls, anti_controls)
        track_controlled_swap(basis, controls, anti_controls, first, second)
        return
    qc.swap(first, second)
    basis[first], basis[second] = basis[second], basis[first]

def apply_controlled_swap(
    qc: Any,
    first: int,
    second: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    apply_controlled_x(qc, second, controls + [first], anti_controls)
    apply_controlled_x(qc, first, controls + [second], anti_controls)
    apply_controlled_x(qc, second, controls + [first], anti_controls)

def apply_rzz_groups(
    qc: Any,
    rzz_targets: list[tuple[int, str, float]],
    controls: list[int],
    anti_controls: list[int],
    qubits: int,
    basis: BasisTracker,
) -> None:
    groups: dict[tuple[str, float], list[int]] = {}
    for wire, kind, angle in rzz_targets:
        groups.setdefault((kind, angle), []).append(wire)
    for (kind, angle), wires in groups.items():
        if len(wires) < 2:
            continue
        anchor = wires[-1]
        others = wires[:-1]
        if kind == "Rxx":
            for wire in wires:
                qc.h(wire)
                basis[wire] = None
        elif kind == "Ryy":
            for wire in wires:
                qc.sdg(wire)
                qc.h(wire)
                basis[wire] = None
        for wire in others:
            qc.cx(wire, anchor)
        apply_gate(qc, anchor, f"Rz({angle!r})", controls, anti_controls, qubits, basis[:])
        for wire in reversed(others):
            qc.cx(wire, anchor)
        if kind == "Rxx":
            for wire in wires:
                qc.h(wire)
        elif kind == "Ryy":
            for wire in wires:
                qc.h(wire)
                qc.s(wire)

def apply_qft_swaps(
    qc: Any,
    wire: int,
    span: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    for i in range(span // 2):
        first = wire + i
        second = wire + span - 1 - i
        if controls or anti_controls:
            apply_controlled_swap(qc, first, second, controls, anti_controls)
        else:
            qc.swap(first, second)

def track_controlled_swap(
    basis: BasisTracker,
    controls: list[int],
    anti_controls: list[int],
    first: int,
    second: int,
) -> None:
    control_values = [basis[control] for control in controls]
    anti_control_values = [basis[anti_control] for anti_control in anti_controls]
    if any(value == 0 for value in control_values) or any(
        value == 1 for value in anti_control_values
    ):
        return
    if any(value is None for value in control_values + anti_control_values):
        if basis[first] is not None and basis[first] == basis[second]:
            return
        basis[first] = None
        basis[second] = None
        return
    basis[first], basis[second] = basis[second], basis[first]

def apply_control_only_z(
    qc: Any,
    controls: list[int],
    basis: BasisTracker,
    *,
    has_column_content: bool,
) -> None:
    if has_column_content or len(controls) < 2:
        return
    target = controls[0]
    remaining_controls = controls[1:]
    apply_controlled_gate(qc, target, "Z", None, remaining_controls, [])
    track_controlled_gate(basis, remaining_controls, [], target, "Z")

def parse_qft_token(token: str) -> QftSpec | None:
    if token.startswith("QFT†"):
        suffix = token.removeprefix("QFT†")
        dagger = True
    elif token.startswith("QFT"):
        suffix = token.removeprefix("QFT")
        dagger = False
    else:
        return None
    if not suffix.isdecimal():
        raise CircuitBuildError(f"unsupported gate token: {token}")
    span = int(suffix)
    if span < 1:
        raise CircuitBuildError(f"unsupported gate token: {token}")
    return QftSpec(span=span, dagger=dagger)

def parse_arithmetic_token(token: str) -> ArithmeticSpec | None:
    if not token.startswith(("inc", "dec")):
        return None
    if re.fullmatch(r"(?:inc|dec)(?:[1-9]|1[0-6])", token) is None:
        raise CircuitBuildError(f"unsupported gate token: {token}")
    return ArithmeticSpec(span=int(token[3:]), decrement=token.startswith("dec"))

def parse_reverse_token(token: str) -> ReverseSpec | None:
    if not token.startswith("rev"):
        return None
    if re.fullmatch(r"rev(?:[1-9]|1[0-6])", token) is None:
        raise CircuitBuildError(f"unsupported gate token: {token}")
    return ReverseSpec(span=int(token[3:]))

def parse_phase_gradient_token(token: str) -> PhaseGradientSpec | None:
    if not token.startswith("PhaseGradient"):
        return None
    if re.fullmatch(r"PhaseGradient(?:[1-9]|1[0-6])", token) is None:
        raise CircuitBuildError(f"unsupported gate token: {token}")
    return PhaseGradientSpec(span=int(token[13:]))

def parse_resizable_token(
    token: str,
) -> QftSpec | ArithmeticSpec | ReverseSpec | PhaseGradientSpec | None:
    return (
        parse_qft_token(token)
        or parse_arithmetic_token(token)
        or parse_reverse_token(token)
        or parse_phase_gradient_token(token)
    )

def apply_arithmetic(
    qc: Any,
    wire: int,
    spec: ArithmeticSpec,
    qubits: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    if wire + spec.span > qubits:
        raise CircuitBuildError("arithmetic span references a wire beyond qubits")
    offsets = range(spec.span) if spec.decrement else reversed(range(spec.span))
    for offset in offsets:
        lower_controls = controls + list(range(wire, wire + offset))
        if lower_controls or anti_controls:
            apply_controlled_x(qc, wire + offset, lower_controls, anti_controls)
        else:
            qc.x(wire + offset)

def resizable_external_controls(
    wire: int,
    span: int,
    controls: list[int],
    anti_controls: list[int],
) -> tuple[list[int], list[int]]:
    def outside_span(control: int) -> bool:
        return control < wire or control >= wire + span

    return (
        [control for control in controls if outside_span(control)],
        [anti_control for anti_control in anti_controls if outside_span(anti_control)],
    )

def apply_qft(
    qc: Any,
    wire: int,
    spec: QftSpec,
    qubits: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    if wire + spec.span > qubits:
        raise CircuitBuildError("QFT span references a wire beyond qubits")
    if spec.dagger:
        for offset in reversed(range(spec.span)):
            for distance in reversed(range(1, spec.span - offset)):
                apply_qft_phase(
                    qc,
                    -math.pi / (1 << distance),
                    control=wire + offset + distance,
                    target=wire + offset,
                    controls=controls,
                    anti_controls=anti_controls,
                )
            apply_qft_h(qc, wire + offset, controls, anti_controls)
        apply_qft_swaps(qc, wire, spec.span, controls, anti_controls)
        return
    apply_qft_swaps(qc, wire, spec.span, controls, anti_controls)
    for offset in range(spec.span):
        apply_qft_h(qc, wire + offset, controls, anti_controls)
        for distance in range(1, spec.span - offset):
            apply_qft_phase(
                qc,
                math.pi / (1 << distance),
                control=wire + offset + distance,
                target=wire + offset,
                controls=controls,
                anti_controls=anti_controls,
            )

def apply_qft_h(
    qc: Any, wire: int, controls: list[int], anti_controls: list[int]
) -> None:
    if controls or anti_controls:
        apply_controlled_gate(qc, wire, "H", None, controls, anti_controls)
        return
    qc.h(wire)

def apply_qft_phase(
    qc: Any,
    phase: float,
    *,
    control: int,
    target: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    if controls or anti_controls:
        apply_controlled_phase(qc, phase, target, controls + [control], anti_controls)
        return
    qc.cp(phase, control, target)

def mark_unknown(basis: BasisTracker, wire: int, span: int) -> None:
    for offset in range(span):
        basis[wire + offset] = None

def track_resizable(
    basis: BasisTracker,
    controls: list[int],
    anti_controls: list[int],
    wire: int,
    span: int,
) -> None:
    control_values = [basis[control] for control in controls]
    anti_control_values = [basis[anti_control] for anti_control in anti_controls]
    if any(value == 0 for value in control_values) or any(
        value == 1 for value in anti_control_values
    ):
        return
    mark_unknown(basis, wire, span)

def apply_controlled_gate(
    qc: Any,
    wire: int,
    base: str,
    angle: str | None,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    upper = base.upper()
    if upper == "X":
        apply_controlled_x(qc, wire, controls, anti_controls)
        return
    if is_sqrt_y_token(base) or is_sqrt_y_dagger_token(base):
        qc.sdg(wire)
        apply_controlled_gate(
            qc,
            wire,
            "X^½" if is_sqrt_y_token(base) else "X^-½",
            None,
            controls,
            anti_controls,
        )
        qc.s(wire)
        return
    if base in {"X^¼", "X^-¼"}:
        qc.h(wire)
        apply_controlled_gate(
            qc,
            wire,
            "T" if base == "X^¼" else "T†",
            None,
            controls,
            anti_controls,
        )
        qc.h(wire)
        return
    if base in {"Y^¼", "Y^-¼"}:
        qc.sdg(wire)
        qc.h(wire)
        apply_controlled_gate(
            qc,
            wire,
            "T" if base == "Y^¼" else "T†",
            None,
            controls,
            anti_controls,
        )
        qc.h(wire)
        qc.s(wire)
        return
    gate = controlled_gate_for_base(qc, base, angle)
    for anti_control in anti_controls:
        qc.x(anti_control)
    control_wires = controls + anti_controls
    append_controlled_gate(qc, gate, control_wires, [wire])
    for anti_control in reversed(anti_controls):
        qc.x(anti_control)

def apply_controlled_phase(
    qc: Any,
    phase: float,
    wire: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    gate = controlled_phase_gate(qc, phase)
    for anti_control in anti_controls:
        qc.x(anti_control)
    control_wires = controls + anti_controls
    append_controlled_gate(qc, gate, control_wires, [wire])
    for anti_control in reversed(anti_controls):
        qc.x(anti_control)

def controlled_phase_gate(qc: Any, phase: float) -> Any:
    if not is_real_qiskit_circuit(qc):
        return ("P", phase)
    from qiskit.circuit.library import PhaseGate  # type: ignore[import-not-found]

    return PhaseGate(phase)

def controlled_gate_for_base(qc: Any, base: str, angle: str | None) -> Any:
    upper = base.upper()
    token = controlled_gate_token(base)
    if not is_real_qiskit_circuit(qc):
        return (token, angle)
    from qiskit.circuit.library import (  # type: ignore[import-not-found]
        HGate,
        PhaseGate,
        RXGate,
        RYGate,
        RZGate,
        SGate,
        SdgGate,
        SXGate,
        SXdgGate,
        TGate,
        TdgGate,
        YGate,
        ZGate,
    )

    if token == "H":
        return HGate()
    if token == "Y":
        return YGate()
    if token == "Z":
        return ZGate()
    if token == "SX":
        return SXGate()
    if token == "SXDG":
        return SXdgGate()
    if upper == "S":
        return SGate()
    if upper in {"S†", "SDG"}:
        return SdgGate()
    if upper == "T":
        return TGate()
    if upper in {"T†", "TDG"}:
        return TdgGate()
    if upper == "P":
        return PhaseGate(parse_angle(angle))
    if upper == "RX":
        return RXGate(parse_angle(angle))
    if upper == "RY":
        return RYGate(parse_angle(angle))
    if upper == "RZ":
        return RZGate(parse_angle(angle))
    raise CircuitBuildError(f"controlled gate token is not supported: {base}")

def controlled_gate_token(base: str) -> str:
    upper = base.upper()
    if is_sqrt_x_token(base):
        return "SX"
    if is_sqrt_x_dagger_token(base):
        return "SXDG"
    if is_sqrt_y_token(base):
        return "SY"
    if is_sqrt_y_dagger_token(base):
        return "SYDG"
    if base in {"X^¼", "X^-¼", "Y^¼", "Y^-¼"}:
        return base
    if upper in {"H", "Y", "Z", "S", "T", "P", "RX", "RY", "RZ"}:
        return upper
    if upper in {"S†", "SDG"}:
        return "S†"
    if upper in {"T†", "TDG"}:
        return "T†"
    raise CircuitBuildError(f"controlled gate token is not supported: {base}")

def is_sqrt_x_token(base: str) -> bool:
    return base in {"√X", "X^½"}

def is_sqrt_x_dagger_token(base: str) -> bool:
    return base in {"√X†", "X^-½"}

def is_sqrt_y_token(base: str) -> bool:
    return base in {"√Y", "Y^½"}

def is_sqrt_y_dagger_token(base: str) -> bool:
    return base in {"√Y†", "Y^-½"}

def is_diagonal_gate_token(base: str) -> bool:
    if base.upper() == "X":
        return False
    return controlled_gate_token(base) in {"Z", "S", "S†", "T", "T†", "P", "RZ"}

def is_real_qiskit_circuit(qc: Any) -> bool:
    return qc.__class__.__module__.startswith("qiskit")

def append_controlled_gate(
    qc: Any, gate: Any, control_wires: list[int], target_wires: list[int]
) -> None:
    if is_real_qiskit_circuit(qc):
        qc.append(gate.control(len(control_wires)), control_wires + target_wires)
    else:
        qc.append(("controlled", gate, list(control_wires), list(target_wires)))

def apply_controlled_x(
    qc: Any, wire: int, controls: list[int], anti_controls: list[int]
) -> None:
    for anti_control in anti_controls:
        qc.x(anti_control)
    qc.mcx(controls + anti_controls, wire)
    for anti_control in reversed(anti_controls):
        qc.x(anti_control)

def track_basis_flip(basis: BasisTracker, wire: int) -> None:
    if basis[wire] is not None:
        basis[wire] ^= 1

def track_controlled_gate(
    basis: BasisTracker,
    controls: list[int],
    anti_controls: list[int],
    wire: int,
    base: str,
) -> None:
    control_values = [basis[control] for control in controls]
    anti_control_values = [basis[anti_control] for anti_control in anti_controls]
    if any(value == 0 for value in control_values) or any(
        value == 1 for value in anti_control_values
    ):
        return
    if is_diagonal_gate_token(base):
        return
    if any(value is None for value in control_values + anti_control_values):
        basis[wire] = None
        return
    if base.upper() in {"X", "Y"}:
        track_basis_flip(basis, wire)
    else:
        basis[wire] = None

def apply_controlled_write(
    qc: Any,
    basis: BasisTracker,
    wire: int,
    *,
    target: int,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    control_values = [basis[control] for control in controls]
    anti_control_values = [basis[anti_control] for anti_control in anti_controls]
    if any(value == 0 for value in control_values) or any(
        value == 1 for value in anti_control_values
    ):
        return
    value = basis[wire]
    if target == 0:
        if value == 0:
            return
        if any(v is None for v in control_values + anti_control_values):
            apply_controlled_reset(qc, wire, controls, anti_controls)
            basis[wire] = None
        else:
            apply_write0(qc, basis, wire)
        return
    if value is None:
        raise CircuitBuildError(
            f"|{target}> requires a deterministic basis state in the dev Qiskit runner"
        )
    if value == target:
        return
    apply_controlled_x(qc, wire, controls, anti_controls)
    track_controlled_gate(basis, controls, anti_controls, wire, "X")

def apply_controlled_reset(
    qc: Any, wire: int, controls: list[int], anti_controls: list[int]
) -> None:
    if not is_real_qiskit_circuit(qc):
        qc.append(("controlled_reset", wire, list(controls), list(anti_controls)))
        return
    auxiliary = shared_projector_auxiliary(qc)[0]
    for control in anti_controls:
        qc.x(control)
    qc.mcx(controls + anti_controls + [wire], auxiliary)
    qc.cx(auxiliary, wire)
    qc.reset(auxiliary)
    for control in reversed(anti_controls):
        qc.x(control)

EQUATORIAL_WRITE_GATES: dict[str, tuple[str, ...]] = {
    "|+>": ("H",),
    "|->": ("X", "H"),
    "|i>": ("H", "S"),
    "|-i>": ("H", "S†"),
}

def apply_equatorial_write(
    qc: Any,
    basis: BasisTracker,
    wire: int,
    base: str,
    controls: list[int],
    anti_controls: list[int],
) -> None:
    prep_gates = EQUATORIAL_WRITE_GATES[base]
    if controls or anti_controls:
        apply_controlled_write(
            qc,
            basis,
            wire,
            target=0,
            controls=controls,
            anti_controls=anti_controls,
        )
        for gate_token in prep_gates:
            apply_controlled_gate(qc, wire, gate_token, None, controls, anti_controls)
            track_controlled_gate(basis, controls, anti_controls, wire, gate_token)
        return
    apply_write0(qc, basis, wire)
    for gate_token in prep_gates:
        if gate_token == "H":
            qc.h(wire)
        elif gate_token == "X":
            qc.x(wire)
        elif gate_token == "S":
            qc.s(wire)
        elif gate_token == "S†":
            qc.sdg(wire)
    basis[wire] = None

def apply_write0(qc: Any, basis: BasisTracker, wire: int) -> None:
    qc.reset(wire)
    basis[wire] = 0

def apply_write1(qc: Any, basis: BasisTracker, wire: int) -> None:
    value = basis[wire]
    if value is None:
        raise CircuitBuildError(
            "|1> requires a deterministic basis state in the dev Qiskit runner"
        )
    if value != 1:
        qc.x(wire)
        basis[wire] = 1
