import { expect, test } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

test.use({ viewport: { width: 1000, height: 760 } })

const QAOA_SHARED_PARAMS_JSON = JSON.stringify({
  cols: [
    ['{初期化'],
    ['H', 'H', 'H', 'H'],
    ['}'],
    [1],
    ['{コスト層'],
    ['Rzz(γ)', 'Rzz(γ)', 1, 1],
    [1, 'Rzz(γ)', 'Rzz(γ)', 1],
    [1, 1, 'Rzz(γ)', 'Rzz(γ)'],
    ['Rzz(γ)', 1, 1, 'Rzz(γ)'],
    ['}'],
    [1],
    ['{ミキサー層'],
    ['Rx(β)', 'Rx(β)', 'Rx(β)', 'Rx(β)'],
    ['}'],
    ['Probability2', 1, 'Probability2', 1],
  ],
  params: { γ: '3π_4', β: 'π_4' },
})

test('shared parameters from a startup URL are saved in My Circuits', async ({ page }) => {
  const circuit = { cols: [['Rx(β)']], params: { β: 'π_4' } }
  await page.goto(`/#${encodeURIComponent(JSON.stringify(circuit))}`)
  await waitForStartupReady(page)

  const savedParams = await page.evaluate(() => {
    const library = JSON.parse(localStorage.getItem('qni.circuit_library.v2') ?? 'null')
    const active = library?.entries.find(
      (entry: { id: string }) => entry.id === library.active_id,
    )
    return active ? JSON.parse(active.circuit_json).params : undefined
  })
  expect(savedParams).toEqual(circuit.params)
})

test('shared parameters survive URL load, popover preset edit, and horizontal scrub', async ({
  page,
}) => {
  await page.goto(`/#${encodeURIComponent(QAOA_SHARED_PARAMS_JSON)}`)
  await waitForStartupReady(page, { waitForStateVector: true })

  const readParams = async () =>
    page.evaluate(() => JSON.parse(decodeURIComponent(location.hash.slice(1))).params)

  await expect.poll(readParams).toEqual({ γ: '3π_4', β: 'π_4' })

  await page.mouse.click(175, 334)
  await page.waitForTimeout(200)

  await page.mouse.click(197, 435)
  await expect.poll(readParams).toEqual({ γ: 'π_2', β: 'π_4' })

  await page.mouse.click(800, 334)
  await page.waitForTimeout(150)

  await page.mouse.move(175, 334)
  await page.mouse.down()
  await page.mouse.move(223, 334, { steps: 8 })
  await page.mouse.up()

  await expect
    .poll(async () => (await readParams()).γ)
    .not.toBe('π_2')
})
