import { expect, test, type Page } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

const openCircuit = async (page: Page, cols: readonly (readonly unknown[])[]) => {
  await page.goto('about:blank')
  await page.goto(`/#${encodeURIComponent(JSON.stringify({ cols }))}`)
  await waitForStartupReady(page, { waitForStateVector: true })
}

const readState = async (page: Page): Promise<number[]> => page.evaluate(async () => {
  const read = (window as unknown as { __eguiReadStateVector: () => Promise<number[]> }).__eguiReadStateVector
  return Array.from(await read()).map(value => Math.round(value * 1e4) / 1e4)
})

const xyControlCases = [
  { name: '•x triggers on |->', cols: [['|->', '|0>'], ['•x', 'X']], state: [0, 0, 0, 0, 0.7071, 0, -0.7071, 0] },
  { name: '•x ignores |+>', cols: [['|+>', '|0>'], ['•x', 'X']], state: [0.7071, 0, 0.7071, 0, 0, 0, 0, 0] },
  { name: '◦x triggers on |+>', cols: [['|+>', '|0>'], ['◦x', 'X']], state: [0, 0, 0, 0, 0.7071, 0, 0.7071, 0] },
  { name: '•y triggers on |-i>', cols: [['|-i>', '|0>'], ['•y', 'X']], state: [0, 0, 0, 0, 0.7071, 0, 0, -0.7071] },
  { name: '◦y triggers on |i>', cols: [['|i>', '|0>'], ['◦y', 'X']], state: [0, 0, 0, 0, 0.7071, 0, 0, 0.7071] },
  { name: 'Quirk ⊖ alias triggers on |->', cols: [['|->', '|0>'], ['⊖', 'X']], state: [0, 0, 0, 0, 0.7071, 0, -0.7071, 0] },
  { name: 'Quirk ⊕ alias triggers on |+>', cols: [['|+>', '|0>'], ['⊕', 'X']], state: [0, 0, 0, 0, 0.7071, 0, 0.7071, 0] },
  { name: 'Quirk (/) alias triggers on |-i>', cols: [['|-i>', '|0>'], ['(/)', 'X']], state: [0, 0, 0, 0, 0.7071, 0, 0, -0.7071] },
  { name: 'Quirk ⊗ alias triggers on |i>', cols: [['|i>', '|0>'], ['⊗', 'X']], state: [0, 0, 0, 0, 0.7071, 0, 0, 0.7071] },
] as const

for (const item of xyControlCases) {
  test(`${item.name} on GPU`, async ({ page }) => {
    await openCircuit(page, item.cols)
    await expect.poll(() => readState(page)).toEqual(item.state)
  })
}
