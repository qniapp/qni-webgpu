import { UI_CONSTANTS } from './generated-ui-constants'
import { fullPaletteCircuitOffsetY, getPaletteGateCenter } from './palette-layout'

type DragOperationInput = {
  cssWidth: number
  gate: string
  wire: string | number
  slot: string | number
  verticalOffset?: number
}

type ScreenshotPlanInput = {
  command?: string
  out?: string
  canvasOut?: string
}

type ParsedOperation = {
  gate: string
  wire: string
  slot: number
}

const GATE_ALIASES = new Map([
  ['h', 0],
  ['hadamard', 0],
  ['x', 1],
  ['y', 2],
  ['z', 3],
  ['sqrtx', 4],
  ['sqrt-x', 4],
  ['sqrt_x', 4],
  ['sx', 4],
  ['s', 5],
  ['sdg', 6],
  ['sdagger', 6],
  ['s†', 6],
  ['s+', 6],
  ['t', 7],
  ['tdg', 8],
  ['tdagger', 8],
  ['t†', 8],
  ['t+', 8],
  ['phase', 9],
  ['p', 9],
  ['rx', 10],
  ['ry', 11],
  ['rz', 12],
  ['rzz', 38],
  ['swap', 13],
  ['c', 14],
  ['control', 14],
  ['anti', 15],
  ['anti-control', 15],
  ['anticontrol', 15],
  ['anti_control', 15],
  ['o', 15],
  ['◦', 15],
  ['bloch', 16],
  ['bloch-display', 16],
  ['blochdisplay', 16],
  ['bloch_display', 16],
  ['sphere', 16],
  ['|0>', 17],
  ['|0⟩', 17],
  ['write0', 17],
  ['write-0', 17],
  ['write_0', 17],
  ['ket0', 17],
  ['ket-0', 17],
  ['|1>', 18],
  ['|1⟩', 18],
  ['write1', 18],
  ['write-1', 18],
  ['write_1', 18],
  ['ket1', 18],
  ['ket-1', 18],
  ['|+>', 39],
  ['|+⟩', 39],
  ['writeplus', 39],
  ['write-plus', 39],
  ['write_plus', 39],
  ['ketplus', 39],
  ['ket-plus', 39],
  ['|->', 40],
  ['|−⟩', 40],
  ['|-⟩', 40],
  ['writeminus', 40],
  ['write-minus', 40],
  ['write_minus', 40],
  ['ketminus', 40],
  ['ket-minus', 40],
  ['|i>', 41],
  ['|i⟩', 41],
  ['writei', 41],
  ['write-i', 41],
  ['write_i', 41],
  ['keti', 41],
  ['ket-i', 41],
  ['|-i>', 42],
  ['|−i⟩', 42],
  ['|-i⟩', 42],
  ['writeminusi', 42],
  ['write-minus-i', 42],
  ['write_minus_i', 42],
  ['ketminusi', 42],
  ['ket-minus-i', 42],
  ['m', 19],
  ['measure', 19],
  ['measurement', 19],
  ['meter', 19],
  ['zdetectcontrolreset', 26],
  ['z-detect-control-reset', 26],
  ['xdetector', 34],
  ['x-detector', 34],
  ['ydetector', 35],
  ['y-detector', 35],
  ['probability', 20],
  ['probability-display', 20],
  ['probabilitydisplay', 20],
  ['probability_display', 20],
  ['spacer', 21],
  ['…', 21],
  ['...', 21],
  ['nop', 21],
  ['qft', 22],
  ['qft†', 23],
  ['qftdagger', 23],
  ['qft-dagger', 23],
  ['qft_dagger', 23],
  ['amps', 24],
  ['amplitude', 24],
  ['amplitude-display', 24],
  ['amplitudedisplay', 24],
  ['amplitude_display', 24],
  ['+1', 36],
  ['inc', 36],
  ['−1', 37],
  ['dec', 37],
  ['zpar', 31],
  ['zparitycontrol', 31],
  ['xpar', 32],
  ['xparitycontrol', 32],
  ['sample', 33],
  ['sample-display', 33],
  ['density', 25],
  ['density-matrix', 25],
  ['density_matrix', 25],
  ['density-display', 25],
  ['densitydisplay', 25],
  ['density_display', 25],
  ['density-matrix-display', 25],
  ['densitymatrixdisplay', 25],
  ['density_matrix_display', 25],
  ['postselect0', 27],
  ['postselect-0', 27],
  ['|0⟩⟨0|', 27],
  ['postselect1', 28],
  ['postselect-1', 28],
  ['|1⟩⟨1|', 28],
  ['postselect-plus', 29],
  ['|+⟩⟨+|', 29],
  ['postselect-minus', 30],
  ['|-⟩⟨-|', 30],
  ['postselect-i', 43],
  ['|i⟩⟨i|', 43],
  ['postselect-minus-i', 44],
  ['|-i⟩⟨-i|', 44],
  ['sqrtxdagger', 45],
  ['x^-½', 45],
  ['sqrty', 46],
  ['y^½', 46],
  ['sqrtydagger', 47],
  ['y^-½', 47],
  ['x^¼', 48],
  ['x^-¼', 49],
  ['y^¼', 50],
  ['y^-¼', 51],
  ['ypar', 52],
  ['yparitycontrol', 52],
  ['rxx', 53],
  ['ryy', 54],
  ['•x', 55],
  ['xcontrol', 55],
  ['x-control', 55],
  ['◦x', 56],
  ['xanticontrol', 56],
  ['x-anti-control', 56],
  ['•y', 57],
  ['ycontrol', 57],
  ['y-control', 57],
  ['◦y', 58],
  ['yanticontrol', 58],
  ['y-anti-control', 58],
  ['rev', 59],
  ['reverse', 59],
  ['reverse-bits', 59],
  ['phasegradient', 60],
  ['phase-gradient', 60],
  ['grad', 60],
  ['xdetectcontrolreset', 61],
  ['x-dcr', 61],
  ['ydetectcontrolreset', 62],
  ['y-dcr', 62],
])

const normalizeGateName = (gate: unknown): string => String(gate || '').trim().toLowerCase()

export const getGateIndex = (gate: unknown): number => {
  const normalized = normalizeGateName(gate)
  if (!GATE_ALIASES.has(normalized)) {
    throw new Error(`Unknown gate: ${gate}`)
  }
  return GATE_ALIASES.get(normalized) as number
}

export const parseWire = (wire: unknown): number => {
  const normalized = String(wire ?? '').trim().toLowerCase().replace(/^q/, '')
  const parsed = Number.parseInt(normalized, 10)
  if (!Number.isInteger(parsed) || parsed < 0) {
    throw new Error(`Invalid wire: ${wire}`)
  }
  return parsed
}

export const parseSlot = (slot: unknown): number => {
  const parsed = Number.parseInt(String(slot ?? '').trim(), 10)
  if (!Number.isInteger(parsed) || parsed < 0) {
    throw new Error(`Invalid slot: ${slot}`)
  }
  return parsed
}

export const parseOperations = (ops: unknown): ParsedOperation[] =>
  String(ops || '')
    .split(',')
    .map((entry) => entry.trim())
    .filter(Boolean)
    .map((entry) => {
      const [gate, wire, slot] = entry.split(':')
      if (!gate || !wire || slot === undefined) {
        throw new Error(`Invalid operation "${entry}". Use gate:wire:slot, for example H:q0:0.`)
      }
      return { gate, wire, slot: parseSlot(slot) }
    })

const defaultScreenshotPath = (command?: string): string =>
  `output/playwright/agent-visual/${command || 'screenshot'}.png`

export const buildScreenshotPlan = ({ command, out, canvasOut }: ScreenshotPlanInput = {}) => ({
  pageOut: out || defaultScreenshotPath(command),
  canvasOut: canvasOut || null,
})

export const buildDragOperation = ({
  cssWidth,
  gate,
  wire,
  slot,
  verticalOffset = 0,
}: DragOperationInput) => {
  const gateIndex = getGateIndex(gate)
  const wireIndex = parseWire(wire)
  const slotIndex = parseSlot(slot)
  const from = getPaletteGateCenter(cssWidth, gateIndex)
  const lineLeftOffset = UI_CONSTANTS.CIRCUIT_PADDING + UI_CONSTANTS.QUBIT_LABEL_WIDTH + UI_CONSTANTS.QUBIT_LABEL_GAP

  return {
    gate,
    gateIndex,
    wire: wireIndex,
    slot: slotIndex,
    from: { x: from.x, y: from.y + verticalOffset },
    to: {
      x: lineLeftOffset + UI_CONSTANTS.GATE_SIZE + slotIndex * UI_CONSTANTS.SLOT_SPACING,
      y: UI_CONSTANTS.LINE_Y + fullPaletteCircuitOffsetY(cssWidth) + wireIndex * UI_CONSTANTS.LINE_GAP + verticalOffset,
    },
  }
}
