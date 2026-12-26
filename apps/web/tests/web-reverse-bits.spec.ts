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

const basisState = (qubits: number, index: number): number[] => {
  const state = new Array<number>(1 << (qubits + 1)).fill(0)
  state[index * 2] = 1
  return state
}

test('rev2 swaps two qubits on GPU', async ({ page }) => {
  await openCircuit(page, [['X', 1], ['rev2']])
  await expect.poll(() => readState(page)).toEqual(basisState(2, 0b10))
})

test('rev3 reverses three qubits on GPU', async ({ page }) => {
  await openCircuit(page, [['X', 1, 1], ['rev3']])
  await expect.poll(() => readState(page)).toEqual(basisState(3, 0b100))
})

test('rev4 reverses four qubits on GPU', async ({ page }) => {
  await openCircuit(page, [['X', 'X', 1, 1], ['rev4']])
  await expect.poll(() => readState(page)).toEqual(basisState(4, 0b1100))
})

test('controlled rev3 only reverses when control is |1>', async ({ page }) => {
  await openCircuit(page, [['X', 'X', 1, 1], ['•', 'rev3']])
  await expect.poll(() => readState(page)).toEqual(basisState(4, 0b1001))
})

test('controlled rev3 leaves target untouched when control is |0>', async ({ page }) => {
  await openCircuit(page, [[1, 'X', 1, 1], ['•', 'rev3']])
  await expect.poll(() => readState(page)).toEqual(basisState(4, 0b0010))
})
