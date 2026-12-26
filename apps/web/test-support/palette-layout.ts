import { UI_CONSTANTS } from './generated-ui-constants'

type Point = { x: number; y: number }

export type PaletteCategory = 'basic' | 'rotation' | 'measure' | 'advanced'

type CellSlot = readonly [number, number, number]

type FlatPaletteGrid = {
  kind: 'flat'
  displayColumns: number
  displayX: number
  totalWidth: number
  totalHeight: number
}

type TabbedPaletteGrid = {
  kind: 'tabbed'
  category: PaletteCategory
  displayColumns: number
  displayX: number
  totalWidth: number
  totalHeight: number
}

type FullPaletteGrid = FlatPaletteGrid | TabbedPaletteGrid

const FULL_LEFT_COLUMNS = 19
const FULL_ROWS = 3

const FULL_LEFT_CELLS: readonly CellSlot[] = [
  [1, 0, 0], [0, 1, 0], [4, 2, 0], [45, 3, 0], [48, 4, 0], [49, 5, 0], [10, 6, 0], [53, 7, 0], [32, 8, 0], [55, 9, 0], [56, 10, 0],
  [39, 11, 0], [40, 12, 0], [34, 13, 0], [61, 14, 0], [29, 15, 0], [30, 16, 0],
  [36, 17, 0], [37, 18, 0],
  [2, 0, 1], [13, 1, 1], [46, 2, 1], [47, 3, 1], [50, 4, 1], [51, 5, 1], [11, 6, 1], [54, 7, 1], [52, 8, 1], [57, 9, 1], [58, 10, 1],
  [41, 11, 1], [42, 12, 1], [35, 13, 1], [62, 14, 1], [43, 15, 1], [44, 16, 1], [22, 17, 1], [23, 18, 1],
  [3, 0, 2], [9, 1, 2], [5, 2, 2], [6, 3, 2], [7, 4, 2], [8, 5, 2],
  [12, 6, 2], [38, 7, 2], [31, 8, 2], [14, 9, 2], [15, 10, 2],
  [17, 11, 2], [18, 12, 2], [19, 13, 2], [26, 14, 2], [27, 15, 2], [28, 16, 2], [59, 17, 2], [60, 18, 2],
]

const CATEGORY_CELLS: Record<PaletteCategory, readonly CellSlot[]> = {
  basic: [
    [1, 0, 0], [0, 1, 0], [4, 2, 0], [45, 3, 0],
    [2, 0, 1], [13, 1, 1], [46, 2, 1], [47, 3, 1], [14, 4, 1], [15, 5, 1],
    [3, 0, 2], [9, 1, 2], [5, 2, 2], [6, 3, 2], [7, 4, 2], [8, 5, 2],
  ],
  rotation: [
    [10, 0, 0], [53, 1, 0], [48, 2, 0], [49, 3, 0], [55, 4, 0], [32, 5, 0],
    [11, 0, 1], [54, 1, 1], [50, 2, 1], [51, 3, 1], [57, 4, 1], [52, 5, 1],
    [12, 0, 2], [38, 1, 2], [56, 2, 2], [58, 3, 2], [31, 5, 2],
  ],
  measure: [
    [39, 0, 0], [40, 1, 0], [34, 2, 0], [61, 3, 0], [29, 4, 0], [30, 5, 0],
    [41, 0, 1], [42, 1, 1], [35, 2, 1], [62, 3, 1], [43, 4, 1], [44, 5, 1],
    [17, 0, 2], [18, 1, 2], [19, 2, 2], [26, 3, 2], [27, 4, 2], [28, 5, 2],
  ],
  advanced: [
    [36, 0, 0], [37, 1, 0],
    [22, 0, 1], [23, 1, 1],
    [59, 0, 2], [60, 1, 2],
  ],
}

const DISPLAY_INDICES = [16, 20, 33, 24, 25]
const INSTRUCTION_INDICES = [21, 63]
const PANEL_MARGIN = 8
const TAB_HEADER_HEIGHT = 22
const TAB_HEADER_GAP = 6
const TAB_CONTENT_Y = TAB_HEADER_HEIGHT + TAB_HEADER_GAP
const TABBED_LEFT_COLUMNS = 6
const TABBED_ROWS = 3
const PITCH_X = UI_CONSTANTS.PALETTE_SIZE + UI_CONSTANTS.PALETTE_GAP
const PITCH_Y = UI_CONSTANTS.PALETTE_SIZE + UI_CONSTANTS.PALETTE_ROW_GAP

const rowWidth = (count: number): number => (count > 0 ? count * PITCH_X - UI_CONSTANTS.PALETTE_GAP : 0)
const columnHeight = (rows: number): number => (rows > 0 ? rows * PITCH_Y - UI_CONSTANTS.PALETTE_ROW_GAP : 0)

const flatPaletteGrid = (): FlatPaletteGrid => {
  const displayColumns = UI_CONSTANTS.PALETTE_DISPLAY_COLUMNS
  const displayX = rowWidth(FULL_LEFT_COLUMNS) + 2 * UI_CONSTANTS.PALETTE_SECTION_GAP + UI_CONSTANTS.PALETTE_SEPARATOR_WIDTH
  return {
    kind: 'flat',
    displayColumns,
    displayX,
    totalWidth: displayX + rowWidth(displayColumns),
    totalHeight: columnHeight(Math.max(FULL_ROWS, UI_CONSTANTS.PALETTE_DISPLAY_ROWS)),
  }
}

const tabbedPaletteGrid = (category: PaletteCategory = 'basic'): TabbedPaletteGrid => {
  const displayColumns = UI_CONSTANTS.PALETTE_DISPLAY_COLUMNS
  const displayX = rowWidth(TABBED_LEFT_COLUMNS) + 2 * UI_CONSTANTS.PALETTE_SECTION_GAP + UI_CONSTANTS.PALETTE_SEPARATOR_WIDTH
  return {
    kind: 'tabbed',
    category,
    displayColumns,
    displayX,
    totalWidth: displayX + rowWidth(displayColumns),
    totalHeight: TAB_CONTENT_Y + columnHeight(TABBED_ROWS),
  }
}

const fullPaletteGridFor = (panelWidth: number, category: PaletteCategory = 'basic'): FullPaletteGrid => {
  const available = panelWidth - 2 * (UI_CONSTANTS.PALETTE_MARGIN_X + UI_CONSTANTS.PALETTE_PADDING_X)
  const flat = flatPaletteGrid()
  return flat.totalWidth <= available ? flat : tabbedPaletteGrid(category)
}

const instructionStartSlot = (columns: number): number => {
  const displays = DISPLAY_INDICES.length
  return displays % columns + INSTRUCTION_INDICES.length > columns
    ? Math.ceil(displays / columns) * columns
    : displays
}

const localPos = (grid: FullPaletteGrid, gateIndex: number): Point => {
  if (grid.kind === 'tabbed') {
    const cell = CATEGORY_CELLS[grid.category].find(([candidate]) => candidate === gateIndex)
    if (cell) {
      return {
        x: cell[1] * PITCH_X,
        y: TAB_CONTENT_Y + cell[2] * PITCH_Y,
      }
    }
    const instructionPos = INSTRUCTION_INDICES.indexOf(gateIndex)
    const slot = instructionPos >= 0
      ? instructionStartSlot(grid.displayColumns) + instructionPos
      : DISPLAY_INDICES.indexOf(gateIndex)
    if (slot >= 0) {
      return {
        x: grid.displayX + (slot % grid.displayColumns) * PITCH_X,
        y: TAB_CONTENT_Y + Math.floor(slot / grid.displayColumns) * PITCH_Y,
      }
    }
    throw new Error(`gate index ${gateIndex} is not visible in category ${grid.category}`)
  }
  const cell = FULL_LEFT_CELLS.find(([candidate]) => candidate === gateIndex)
  if (cell) {
    return { x: cell[1] * PITCH_X, y: cell[2] * PITCH_Y }
  }
  const instructionPos = INSTRUCTION_INDICES.indexOf(gateIndex)
  const slot = instructionPos >= 0
    ? instructionStartSlot(grid.displayColumns) + instructionPos
    : DISPLAY_INDICES.indexOf(gateIndex)
  if (slot >= 0) {
    return {
      x: grid.displayX + (slot % grid.displayColumns) * PITCH_X,
      y: Math.floor(slot / grid.displayColumns) * PITCH_Y,
    }
  }
  throw new Error(`unknown palette gate index: ${gateIndex}`)
}

export const getPaletteGateCenter = (
  cssWidth: number,
  gateIndex: number,
  category: PaletteCategory = 'basic',
): Point => {
  const panelWidth = cssWidth - 2 * PANEL_MARGIN
  const grid = fullPaletteGridFor(panelWidth, category)
  const offset = (panelWidth - grid.totalWidth) / 2
  const startX = PANEL_MARGIN + Math.sign(offset) * Math.round(Math.abs(offset))
  const local = localPos(grid, gateIndex)
  return {
    x: startX + local.x + UI_CONSTANTS.PALETTE_SIZE / 2,
    y: UI_CONSTANTS.PALETTE_ROW_Y + local.y + UI_CONSTANTS.PALETTE_SIZE / 2,
  }
}

const TAB_WIDTHS: Record<PaletteCategory, number> = {
  basic: 46,
  rotation: 50,
  measure: 52,
  advanced: 42,
}
const TAB_ORDER: readonly PaletteCategory[] = ['basic', 'rotation', 'measure', 'advanced']
const TAB_GAP = 10

export const getPaletteCategoryTabCenter = (
  cssWidth: number,
  category: PaletteCategory,
): Point | null => {
  const panelWidth = cssWidth - 2 * PANEL_MARGIN
  const grid = fullPaletteGridFor(panelWidth, category)
  if (grid.kind !== 'tabbed') return null
  const offset = (panelWidth - grid.totalWidth) / 2
  const startX = PANEL_MARGIN + Math.sign(offset) * Math.round(Math.abs(offset))
  let x = 0
  for (const cat of TAB_ORDER) {
    const w = TAB_WIDTHS[cat]
    if (cat === category) {
      return {
        x: startX + x + w / 2,
        y: UI_CONSTANTS.PALETTE_ROW_Y + TAB_HEADER_HEIGHT / 2,
      }
    }
    x += w + TAB_GAP
  }
  return null
}

export const fullPaletteCircuitOffsetY = (cssWidth: number): number =>
  fullPaletteGridFor(cssWidth - 2 * PANEL_MARGIN).totalHeight - columnHeight(UI_CONSTANTS.PALETTE_DISPLAY_ROWS)
