import { expect, test, type Page } from '@playwright/test'
import {
  getPaletteCategoryTabCenter,
  getPaletteGateCenter,
  type PaletteCategory,
} from '../test-support/palette-layout'
import {
  UI_CONSTANTS,
  dragPointer,
  getCircuitCellCenter,
  pollForValue,
  waitForStartupReady,
  waitForValue,
  type Point,
} from './support/web-spec-helpers'

type Layout = { cells: Point[][] }

const EGUI_PANEL_MARGIN = 8
const PALETTE_ENTRY_COUNT = 64
const EMPTY = '#%7B%22cols%22%3A%5B%5D%7D'
const BELL = `#${encodeURIComponent(JSON.stringify({ cols: [['H'], ['•', 'X'], ['Measure', 'Measure']] }))}`

const open = async (page: Page, hash: string): Promise<Layout> => {
  await page.goto('/' + hash)
  await waitForStartupReady(page, { waitForStateVector: true })
  return waitForValue(
    async () => JSON.parse(await page.evaluate(() => String(Reflect.get(window, '__qniLayoutJson') ?? 'null'))) as Layout | null,
    (layout) => (layout?.cells.length ?? 0) > 0,
    'circuit geometry was not published',
  ) as Promise<Layout>
}

const hoveredPaletteIndex = async (page: Page, at: Point, expected: number | null): Promise<number | null> => {
  await page.mouse.move(at.x, at.y)
  return pollForValue(
    async () => JSON.parse(await page.evaluate(() => String(Reflect.get(window, '__qniHoverSnapshotJson') ?? 'null')))?.hoveredPaletteIndex ?? null,
    (index) => index === expected,
    { timeout: 2_000 },
  )
}

const paletteCenter = (width: number, index: number, category: PaletteCategory = 'gates'): Point => {
  const center = getPaletteGateCenter(width, index, category)
  return { x: center.x, y: center.y + EGUI_PANEL_MARGIN }
}

const TAB_CATEGORIES: readonly { category: PaletteCategory; indices: readonly number[] }[] = [
  { category: 'gates', indices: [0, 1, 2, 3, 4, 45, 46, 47, 48, 49, 50, 51, 5, 6, 7, 8, 9, 10, 11, 12, 13, 38, 53, 54] },
  { category: 'control', indices: [14, 15, 31, 32, 52, 55, 56, 57, 58] },
  { category: 'probes', indices: [17, 18, 39, 40, 41, 42, 19, 26, 34, 35, 61, 62, 27, 28, 29, 30, 43, 44] },
  { category: 'multi', indices: [36, 37, 22, 23, 59, 60] },
  { category: 'display', indices: [16, 20, 33, 24, 25, 21, 63] },
]

const EMPTY_AFTER = { '4x2': [63], '3x3': [25, 63] } as const

for (const { rightGrid, ...viewport } of [
  { width: 1280, height: 800, rightGrid: '3x3' },
  { width: 1000, height: 800, rightGrid: '3x3' },
  { width: 960, height: 800, rightGrid: '3x3' },
  { width: 640, height: 600, rightGrid: '3x3' },
  { width: 600, height: 580, rightGrid: '3x3' },
  { width: 900, height: 800, rightGrid: '3x3' },
  { width: 840, height: 800, rightGrid: '3x3' },
  { width: 800, height: 800, rightGrid: '3x3' },
] as const) {
  test.describe(`${viewport.width}x${viewport.height}`, () => {
    test.use({ viewport })

    test('every palette gate centre hovers that gate', async ({ page }) => {
      await open(page, EMPTY)
      const isTabbed = getPaletteCategoryTabCenter(viewport.width, 'gates') !== null
      if (!isTabbed) {
        const hovered: (number | null)[] = []
        for (let index = 0; index < PALETTE_ENTRY_COUNT; index += 1) {
          hovered.push(await hoveredPaletteIndex(page, paletteCenter(viewport.width, index), index))
        }
        expect(hovered).toEqual(Array.from({ length: PALETTE_ENTRY_COUNT }, (_, index) => index))
      } else {
        const seen = new Set<number>()
        for (const { category, indices } of TAB_CATEGORIES) {
          const tab = getPaletteCategoryTabCenter(viewport.width, category)!
          await page.mouse.click(tab.x, tab.y + EGUI_PANEL_MARGIN)
          for (const index of indices) {
            const actual = await hoveredPaletteIndex(page, paletteCenter(viewport.width, index, category), index)
            expect(actual).toBe(index)
            seen.add(index)
          }
        }
        expect(seen.size).toBe(PALETTE_ENTRY_COUNT)
      }
    })

    test(`the empty slots of the ${rightGrid} right section are not palette items`, async ({ page }) => {
      await open(page, EMPTY)
      const displayTab = getPaletteCategoryTabCenter(viewport.width, 'display')
      if (displayTab) {
        await page.mouse.click(displayTab.x, displayTab.y + EGUI_PANEL_MARGIN)
      }
      const hovered: (number | null)[] = []
      for (const index of EMPTY_AFTER[rightGrid]) {
        const item = paletteCenter(viewport.width, index, 'display')
        await waitForValue(
          () => hoveredPaletteIndex(page, item, index),
          hoveredIndex => hoveredIndex === index,
          `item ${index} was not hovered before probing the empty slot`,
        )
        const gap = { x: item.x + UI_CONSTANTS.PALETTE_SIZE + UI_CONSTANTS.PALETTE_GAP, y: item.y }
        hovered.push(await hoveredPaletteIndex(page, gap, null))
      }
      expect(hovered).toEqual(EMPTY_AFTER[rightGrid].map(() => null))
    })

    test('a palette gate drops onto the first wire below the palette', async ({ page }) => {
      const layout = await open(page, EMPTY)
      await dragPointer(page, paletteCenter(viewport.width, 0), layout.cells[0][0])
      await expect.poll(() => JSON.parse(decodeURIComponent(new URL(page.url()).hash.slice(1))).cols).toEqual([['H']])
    })
  })
}

for (const width of [1000, 1024]) {
  test.describe(`1440 to ${width}px three-row palette`, () => {
    test.beforeEach(async ({ page }) => {
      await page.setViewportSize({ width: 1440, height: 800 })
      await open(page, EMPTY)
      await page.setViewportSize({ width, height: 800 })
      const first = paletteCenter(width, 0, 'gates')
      await page.mouse.move(first.x, first.y)
      await waitForValue(
        () => page.evaluate(() => JSON.parse(String(Reflect.get(window, '__qniHoverSnapshotJson') ?? 'null'))?.hoveredPaletteIndex),
        index => index === 0,
        'resized palette did not reach its first item',
      )
    })

    test('every palette item remains reachable after shrinking', async ({ page }) => {
      const isTabbed = getPaletteCategoryTabCenter(width, 'gates') !== null
      if (!isTabbed) {
        const hovered: (number | null)[] = []
        for (let index = 0; index < PALETTE_ENTRY_COUNT; index += 1) {
          hovered.push(await hoveredPaletteIndex(page, paletteCenter(width, index), index))
        }
        expect(hovered).toEqual(Array.from({ length: PALETTE_ENTRY_COUNT }, (_, index) => index))
      } else {
        const seen = new Set<number>()
        for (const { category, indices } of TAB_CATEGORIES) {
          const tab = getPaletteCategoryTabCenter(width, category)!
          await page.mouse.click(tab.x, tab.y + EGUI_PANEL_MARGIN)
          for (const index of indices) {
            const actual = await hoveredPaletteIndex(page, paletteCenter(width, index, category), index)
            expect(actual).toBe(index)
            seen.add(index)
          }
        }
        expect(seen.size).toBe(PALETTE_ENTRY_COUNT)
      }
    })

    test('toolbar stays inside the viewport above the palette after shrinking', async ({ page }) => {
      const toolbar = await page.evaluate(() =>
        ['Picker', 'Undo', 'Redo', 'Clear', 'Duplicate', 'Lock', 'Tutorial']
          .map(name => Reflect.get(window, `__qniToolbar${name}GeometryJson`))
          .map(raw => typeof raw === 'string' && raw.length > 0
            ? JSON.parse(raw) as { left: number; right: number; top: number; bottom: number }
            : null),
      )
      const paletteTop = paletteCenter(width, 0).y - UI_CONSTANTS.PALETTE_SIZE / 2 - UI_CONSTANTS.PALETTE_PADDING_Y
      expect(toolbar.every(rect => rect !== null && rect.left >= 0 && rect.right <= width
        && rect.top >= 0 && rect.bottom < paletteTop)).toBe(true)
    })

    test('circuit shifts down for the third palette row after shrinking', async ({ page }) => {
      const layout = await page.evaluate(() => JSON.parse(String(Reflect.get(window, '__qniLayoutJson'))) as Layout)
      expect(layout.cells[0][0].y).toBe(getCircuitCellCenter(width).y)
    })
  })
}

test.describe('1280x800 screenshot', () => {
  test.use({ viewport: { width: 1280, height: 800 } })

  test('wide palette keeps its size with visual instructions in the right section', async ({ page }) => {
    await open(page, BELL)
    await expect(page).toHaveScreenshot('palette-1280x800.png')
  })
})

test.describe('1000x800 screenshot', () => {
  test.use({ viewport: { width: 1000, height: 800 } })

  test('palette fits in three rows with displays and visual instructions beside the top gate rows', async ({ page }) => {
    await open(page, BELL)
    await expect(page).toHaveScreenshot('palette-1000x800.png')
  })
})

test.describe('800x800 screenshot', () => {
  test.use({ viewport: { width: 800, height: 800 } })

  test('palette switches to tabbed two-row layout above the circuit', async ({ page }) => {
    await open(page, BELL)
    await expect(page).toHaveScreenshot('palette-800x800.png')
  })
})
