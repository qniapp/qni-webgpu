import { expect, test, type Page } from '@playwright/test'
import { readBlochVectors, waitForStartupReady } from './support/web-spec-helpers'

const openCircuit = async (page: Page, cols: unknown[][]) => {
  await page.goto('about:blank')
  await page.goto(`/#${encodeURIComponent(JSON.stringify({ cols }))}`)
  await waitForStartupReady(page, { waitForStateVector: true })
}

const readState = async (page: Page): Promise<number[]> => page.evaluate(async () => {
  const read = (window as unknown as { __eguiReadStateVector: () => Promise<number[]> }).__eguiReadStateVector
  return Array.from(await read()).map(value => Math.round(value * 1e4) / 1e4)
})

const roundBloch = (v: { x: number; y: number; z: number }) => ({
  x: Math.round(v.x * 1e3) / 1e3 || 0,
  y: Math.round(v.y * 1e3) / 1e3 || 0,
  z: Math.round(v.z * 1e3) / 1e3 || 0,
})

const equatorialCases = [
  { token: '|+>', bloch: { x: 1, y: 0, z: 0 }, state: [0.7071, 0, 0.7071, 0] },
  { token: '|->', bloch: { x: -1, y: 0, z: 0 }, state: [0.7071, 0, -0.7071, 0] },
  { token: '|i>', bloch: { x: 0, y: 1, z: 0 }, state: [0.7071, 0, 0, 0.7071] },
  { token: '|-i>', bloch: { x: 0, y: -1, z: 0 }, state: [0.7071, 0, 0, -0.7071] },
] as const

for (const item of equatorialCases) {
  test(`${item.token} resets |1> to its equatorial state on GPU`, async ({ page }) => {
    await openCircuit(page, [['X'], [item.token]])
    await expect.poll(() => readState(page)).toEqual(item.state)
  })

  test(`${item.token} places Bloch vector on the equator`, async ({ page }) => {
    await openCircuit(page, [['X'], [item.token], ['Bloch']])
    await expect.poll(async () => {
      const vectors = await readBlochVectors(page)
      return vectors.length > 0 ? roundBloch(vectors[0]) : null
    }).toEqual(item.bloch)
  })
}

test('controlled |+> leaves target untouched when control is |0>', async ({ page }) => {
  await openCircuit(page, [[1, 'X'], ['•', '|+>']])
  await expect.poll(() => readState(page)).toEqual([0, 0, 0, 0, 1, 0, 0, 0])
})

test('controlled |+> resets target to |+> when control is |1>', async ({ page }) => {
  await openCircuit(page, [['X', 'X'], ['•', '|+>']])
  await expect.poll(() => readState(page)).toEqual([0, 0, 0.7071, 0, 0, 0, 0.7071, 0])
})
