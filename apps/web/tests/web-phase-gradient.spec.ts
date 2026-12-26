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

const round4 = (value: number): number => {
  const rounded = Math.round(value * 1e4) / 1e4
  return Object.is(rounded, -0) ? 0 : rounded
}

const gradientState = (qubits: number): number[] => {
  const n = 1 << qubits
  const amp = 1 / Math.sqrt(n)
  const out: number[] = []
  for (let k = 0; k < n; k++) {
    const angle = (Math.PI * k) / n
    out.push(round4(amp * Math.cos(angle)), round4(amp * Math.sin(angle)))
  }
  return out
}

test('PhaseGradient1 matches S on |+>', async ({ page }) => {
  await openCircuit(page, [['H'], ['PhaseGradient1']])
  await expect.poll(() => readState(page)).toEqual(gradientState(1))
})

test('PhaseGradient2 applies 0, pi/4, pi/2, 3pi/4 phases on GPU', async ({ page }) => {
  await openCircuit(page, [['H', 'H'], ['PhaseGradient2']])
  await expect.poll(() => readState(page)).toEqual(gradientState(2))
})

test('PhaseGradient3 applies pi*k/8 phases on GPU', async ({ page }) => {
  await openCircuit(page, [['H', 'H', 'H'], ['PhaseGradient3']])
  await expect.poll(() => readState(page)).toEqual(gradientState(3))
})

test('controlled PhaseGradient2 only phases when control is |1>', async ({ page }) => {
  await openCircuit(page, [['X', 'H', 'H'], ['•', 'PhaseGradient2']])
  const expected = new Array<number>(16).fill(0)
  const grad = gradientState(2)
  for (let k = 0; k < 4; k++) {
    expected[(k * 2 + 1) * 2] = grad[k * 2]
    expected[(k * 2 + 1) * 2 + 1] = grad[k * 2 + 1]
  }
  await expect.poll(() => readState(page)).toEqual(expected)
})

test('controlled PhaseGradient2 leaves target unphased when control is |0>', async ({ page }) => {
  await openCircuit(page, [[1, 'H', 'H'], ['•', 'PhaseGradient2']])
  const expected = new Array<number>(16).fill(0)
  for (let k = 0; k < 4; k++) {
    expected[(k * 2) * 2] = 0.5
  }
  await expect.poll(() => readState(page)).toEqual(expected)
})
