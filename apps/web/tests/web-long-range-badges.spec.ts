import { expect, test } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

test.use({ viewport: { width: 1000, height: 620 } })

function buildLongRange16QubitCircuit() {
  const col0 = Array(16).fill(1)
  col0[0] = 'H'
  col0[15] = 'H'
  const col1 = Array(16).fill(1)
  col1[0] = 'Rzz(γ)'
  col1[15] = 'Rzz(γ)'
  const col2 = Array(16).fill(1)
  col2[0] = '•'
  col2[15] = 'X'
  return JSON.stringify({
    cols: [col0, col1, col2],
    params: { γ: '3π_4' },
  })
}

test('off-screen long-range badges jump between q0 and q15 and drag edge auto-scrolls', async ({
  page,
}) => {
  await page.goto(`/#${encodeURIComponent(buildLongRange16QubitCircuit())}`)
  await waitForStartupReady(page, { waitForStateVector: true })

  const readCellY = async (col: number, wire: number) =>
    page.evaluate(([c, w]) => {
      const raw = (window as unknown as { __qniLayoutJson?: string }).__qniLayoutJson || '{}'
      return JSON.parse(raw).cells?.[c]?.[w]?.y ?? -1
    }, [col, wire] as const)

  const readCellX = async (col: number, wire: number) =>
    page.evaluate(([c, w]) => {
      const raw = (window as unknown as { __qniLayoutJson?: string }).__qniLayoutJson || '{}'
      return JSON.parse(raw).cells?.[c]?.[w]?.x ?? -1
    }, [col, wire] as const)

  const initialQ0Y = await readCellY(1, 0)
  const initialQ15Y = await readCellY(1, 15)
  expect(initialQ0Y).toBeGreaterThan(240)
  expect(initialQ0Y).toBeLessThan(460)
  expect(initialQ15Y).toBeGreaterThan(620)

  const badgeX = await readCellX(1, 0)

  // Click the bottom ↓q15 badge to jump down to q15
  await page.mouse.click(badgeX, 620 - 14)
  await expect.poll(() => readCellY(1, 15)).toBeLessThan(610)
  await expect.poll(() => readCellY(1, 15)).toBeGreaterThan(240)

  // Click the top ↑q0 badge (just below the floating palette) to jump back up to q0
  await page.mouse.click(badgeX, 254)
  await expect.poll(() => readCellY(1, 0)).toBeGreaterThan(240)
  await expect.poll(() => readCellY(1, 0)).toBeLessThan(460)

  // Drag H at (0, 0) to the bottom edge of the viewport to verify drag edge auto-scroll
  const hX = await readCellX(0, 0)
  const hY = await readCellY(0, 0)
  await page.mouse.move(hX, hY)
  await page.mouse.down()
  await page.mouse.move(hX, 610, { steps: 6 })
  await expect.poll(() => readCellY(1, 0)).toBeLessThan(initialQ0Y - 40)
  await page.mouse.up()
})
