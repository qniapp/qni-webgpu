import { UI_CONSTANTS } from './generated-ui-constants'

// Mirrors the full palette layout in `src/layout/palette.rs`.

type Point = { x: number; y: number }

export type PaletteCategory = 'basic' | 'rotation' | 'measure' | 'advanced'

type FlatPaletteGrid = {
  kind: 'flat'
  row1Columns: number
  row2Columns: number
  displayColumns: number
  displayRows: number
  displayX: number
  totalWidth: number
  totalHeight: number
  rows: number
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

const ROW1_INDICES = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 38, 36, 37]
const ROW1_COUNT = ROW1_INDICES.length
const ROW2_INDICES = [13, 14, 15, 31, 32, 17, 18, 19, 26, 34, 35, 22, 23, 27, 28, 29, 30]
const CATEGORY_INDICES: Record<PaletteCategory, readonly number[]> = {
  basic: [0, 1, 2, 3, 4, 5, 6, 7, 8, 13, 14, 15],
  rotation: [9, 10, 11, 12, 38, 31, 32],
  measure: [17, 18, 19, 26, 34, 35],
  advanced: [36, 37, 22, 23, 27, 28, 29, 30],
}
// 表示と、見た目のための指示（注釈や空きマス）。
const DISPLAY_INDICES = [16, 20, 33, 24, 25]
const INSTRUCTION_INDICES = [21, 39]
const PANEL_MARGIN = 8
const FLAT_DISPLAY_GRID_CHOICES = [
  { columns: UI_CONSTANTS.PALETTE_DISPLAY_COLUMNS, rows: UI_CONSTANTS.PALETTE_DISPLAY_ROWS },
  { columns: 3, rows: 3 },
]
const TAB_HEADER_HEIGHT = 22
const TAB_HEADER_GAP = 6
const TAB_CONTENT_Y = TAB_HEADER_HEIGHT + TAB_HEADER_GAP
const TABBED_LEFT_COLUMNS = 6
const TABBED_ROWS = 2
const PITCH_X = UI_CONSTANTS.PALETTE_SIZE + UI_CONSTANTS.PALETTE_GAP
const PITCH_Y = UI_CONSTANTS.PALETTE_SIZE + UI_CONSTANTS.PALETTE_ROW_GAP

const rowWidth = (count: number): number => (count > 0 ? count * PITCH_X - UI_CONSTANTS.PALETTE_GAP : 0)
const columnHeight = (rows: number): number => (rows > 0 ? rows * PITCH_Y - UI_CONSTANTS.PALETTE_ROW_GAP : 0)
const balancedColumns = (count: number, limit: number): number => Math.ceil(count / Math.ceil(count / limit))
const rowCounts = (count: number, columns: number): number[] =>
  Array.from({ length: Math.ceil(count / columns) }, (_, row) => Math.min(count - row * columns, columns))

const flatPaletteGrid = (limit: number, displayColumns: number, displayRows: number): FlatPaletteGrid | null => {
  const row1Columns = balancedColumns(ROW1_COUNT, limit)
  const row2Columns = balancedColumns(ROW2_INDICES.length, limit)
  const gateRows = [...rowCounts(ROW1_COUNT, row1Columns), ...rowCounts(ROW2_INDICES.length, row2Columns)]
  if (gateRows.length !== displayRows) return null
  const besideWidth = Math.max(0, ...gateRows.slice(0, displayRows).map(rowWidth))
  const displayX = besideWidth + 2 * UI_CONSTANTS.PALETTE_SECTION_GAP + UI_CONSTANTS.PALETTE_SEPARATOR_WIDTH
  const rows = Math.max(gateRows.length, displayRows)
  return {
    kind: 'flat',
    row1Columns,
    row2Columns,
    displayColumns,
    displayRows,
    displayX,
    totalWidth: Math.max(displayX + rowWidth(displayColumns), ...gateRows.map(rowWidth)),
    totalHeight: columnHeight(rows),
    rows,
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
  let best: FlatPaletteGrid | undefined
  for (const { columns, rows } of FLAT_DISPLAY_GRID_CHOICES) {
    for (let limit = ROW2_INDICES.length; limit >= 1; limit -= 1) {
      const grid = flatPaletteGrid(limit, columns, rows)
      if (grid && grid.totalWidth <= available && (!best || grid.totalHeight < best.totalHeight)) {
        best = grid
      }
    }
  }
  return best ?? tabbedPaletteGrid(category)
}

// Spacer and the comment block follow the displays, moving to the next row
// together when they would otherwise be split across rows.
const instructionStartSlot = (columns: number): number => {
  const displays = DISPLAY_INDICES.length
  return displays % columns + INSTRUCTION_INDICES.length > columns
    ? Math.ceil(displays / columns) * columns
    : displays
}

const localPos = (grid: FullPaletteGrid, gateIndex: number): Point => {
  if (grid.kind === 'tabbed') {
    const catIndices = CATEGORY_INDICES[grid.category]
    const catPos = catIndices.indexOf(gateIndex)
    if (catPos >= 0) {
      return {
        x: (catPos % TABBED_LEFT_COLUMNS) * PITCH_X,
        y: TAB_CONTENT_Y + Math.floor(catPos / TABBED_LEFT_COLUMNS) * PITCH_Y,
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
  const row1Pos = ROW1_INDICES.indexOf(gateIndex)
  if (row1Pos >= 0) {
    return { x: (row1Pos % grid.row1Columns) * PITCH_X, y: Math.floor(row1Pos / grid.row1Columns) * PITCH_Y }
  }
  const row2Pos = ROW2_INDICES.indexOf(gateIndex)
  if (row2Pos >= 0) {
    const row = Math.ceil(ROW1_COUNT / grid.row1Columns) + Math.floor(row2Pos / grid.row2Columns)
    return { x: (row2Pos % grid.row2Columns) * PITCH_X, y: row * PITCH_Y }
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

/** Canvas position of a full-palette gate's centre on a `cssWidth` px canvas. */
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
  basic: 44,
  rotation: 62,
  measure: 62,
  advanced: 70,
}
const TAB_ORDER: readonly PaletteCategory[] = ['basic', 'rotation', 'measure', 'advanced']
const TAB_GAP = 10

/** Canvas position of a category tab's centre when the tabbed palette is active. */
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

/**
 * How far the full palette moves the circuit down from `LINE_Y` on a
 * `cssWidth` px canvas: `0` while it fits in two rows.
 */
export const fullPaletteCircuitOffsetY = (cssWidth: number): number =>
  fullPaletteGridFor(cssWidth - 2 * PANEL_MARGIN).totalHeight - columnHeight(UI_CONSTANTS.PALETTE_DISPLAY_ROWS)
