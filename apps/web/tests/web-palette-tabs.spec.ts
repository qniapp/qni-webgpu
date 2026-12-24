import { expect, test } from '@playwright/test'
import { fullPaletteCircuitOffsetY, getPaletteGateCenter } from '../test-support/palette-layout'
import {
  dragPointer,
  releasePointer,
  UI_CONSTANTS,
  waitForStartupReady,
} from './support/web-spec-helpers'

const HASH_COLS = (url: string): unknown[] => {
  const hash = new URL(url).hash.slice(1)
  return hash ? JSON.parse(decodeURIComponent(hash)).cols : []
}

test.use({ viewport: { width: 800, height: 800 } })

test('compact horizontal viewport shows tabbed palette and switches categories on click', async ({ page }) => {
  await page.goto('/#' + encodeURIComponent('{"cols":[]}'))
  await waitForStartupReady(page, { waitForStateVector: true })

  const canvas = page.locator('#egui-canvas')
  const box = (await canvas.boundingBox())!
  const panelWidth = box.width - 16
  const tabbedWidth = 482
  const startX = 8 + Math.round((panelWidth - tabbedWidth) / 2)
  // In canvas-local coords: toolbar (40) + CentralPanel top margin (8) + PALETTE_ROW_Y (40) - 40?
  // Note: getPaletteGateCenter(800, 0).y = PALETTE_ROW_Y (40) + TAB_CONTENT_Y (28) + 20 = 88 -> with margin + toolbar:
  // Actually CentralPanel starts below toolbar (top=36..40), let's measure via Basic tab y = rxCenter.y - 20 - 28 + 11.
  const basicH = getPaletteGateCenter(box.width, 0, 'basic')
  const EGUI_PANEL_MARGIN = 8
  const tabCenterY = EGUI_PANEL_MARGIN + basicH.y - UI_CONSTANTS.PALETTE_SIZE / 2 - 28 + 11

  // Click the "Rotation" tab (Basic width=44, gap=10, Rotation width=62).
  const rotationTabX = startX + 44 + 10 + 31
  await page.mouse.click(box.x + rotationTabX, box.y + tabCenterY)
  await page.waitForTimeout(150)

  // Drag Rx (gate index 10) from the Rotation tab onto wire 0, slot 0.
  const rxCenter = getPaletteGateCenter(box.width, 10, 'rotation')
  const target = {
    x: EGUI_PANEL_MARGIN + UI_CONSTANTS.LINE_LEFT_OFFSET + UI_CONSTANTS.GATE_SIZE,
    y: EGUI_PANEL_MARGIN + UI_CONSTANTS.LINE_Y + fullPaletteCircuitOffsetY(box.width),
  }
  await dragPointer(page, { x: rxCenter.x, y: EGUI_PANEL_MARGIN + rxCenter.y }, target)
  await releasePointer(page, target)

  await expect.poll(() => JSON.stringify(HASH_COLS(page.url()))).toContain('Rx(')
})
