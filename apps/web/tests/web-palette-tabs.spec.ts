import { expect, test } from '@playwright/test'
import { fullPaletteCircuitOffsetY, getPaletteCategoryTabCenter, getPaletteGateCenter } from '../test-support/palette-layout'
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

test('compact horizontal viewport shows 5-tab palette and switches categories on click', async ({ page }) => {
  await page.goto('/#' + encodeURIComponent('{"cols":[]}'))
  await waitForStartupReady(page, { waitForStateVector: true })

  const canvas = page.locator('#egui-canvas')
  const box = (await canvas.boundingBox())!
  const EGUI_PANEL_MARGIN = 8

  const displayTab = getPaletteCategoryTabCenter(box.width, 'display')!
  await page.mouse.click(box.x + displayTab.x, box.y + displayTab.y + EGUI_PANEL_MARGIN)
  await page.waitForTimeout(150)

  const blochCenter = getPaletteGateCenter(box.width, 16, 'display')
  const target = {
    x: EGUI_PANEL_MARGIN + UI_CONSTANTS.LINE_LEFT_OFFSET + UI_CONSTANTS.GATE_SIZE,
    y: EGUI_PANEL_MARGIN + UI_CONSTANTS.LINE_Y + fullPaletteCircuitOffsetY(box.width),
  }
  await dragPointer(page, { x: blochCenter.x, y: EGUI_PANEL_MARGIN + blochCenter.y }, target)
  await releasePointer(page, target)

  await expect.poll(() => JSON.stringify(HASH_COLS(page.url()))).toContain('Bloch')
})
