import { expect, test, type Page } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

const openCircuit = async (page: Page, cols: readonly (readonly unknown[])[]) => {
  await page.goto('about:blank')
  await page.goto(`/#${encodeURIComponent(JSON.stringify({ cols }))}`)
  await waitForStartupReady(page, { waitForStateVector: true })
}

const readState = async (page: Page): Promise<number[]> => page.evaluate(async () => {
  const read = (window as unknown as { __eguiReadStateVector: () => Promise<number[]> }).__eguiReadStateVector
  return Array.from(await read()).map(value => {
    const rounded = Math.round(value * 1e4) / 1e4
    return Object.is(rounded, -0) ? 0 : rounded
  })
})

const PLUS = [0.7071, 0, 0.7071, 0]
const PLUS_I = [0.7071, 0, 0, 0.7071]

test('XDetectControlReset on |-> fires controlled X and resets wire to |+>', async ({ page }) => {
  await openCircuit(page, [['|->', 1], ['XDetectControlReset', 'X']])
  await expect.poll(() => readState(page)).toEqual([0, 0, 0, 0, ...PLUS])
})

test('XDetectControlReset on |+> skips controlled X and keeps wire in |+>', async ({ page }) => {
  await openCircuit(page, [['|+>', 1], ['XDetectControlReset', 'X']])
  await expect.poll(() => readState(page)).toEqual([...PLUS, 0, 0, 0, 0])
})

test('YDetectControlReset on |-i> fires controlled X and resets wire to |i>', async ({ page }) => {
  await openCircuit(page, [['|-i>', 1], ['YDetectControlReset', 'X']])
  await expect.poll(() => readState(page)).toEqual([0, 0, 0, 0, ...PLUS_I])
})

test('YDetectControlReset on |i> skips controlled X and keeps wire in |i>', async ({ page }) => {
  await openCircuit(page, [['|i>', 1], ['YDetectControlReset', 'X']])
  await expect.poll(() => readState(page)).toEqual([...PLUS_I, 0, 0, 0, 0])
})
