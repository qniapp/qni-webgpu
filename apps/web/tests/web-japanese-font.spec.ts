import { expect, test, type Page } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

async function openCircuit(page: Page, cols: readonly (readonly string[])[]) {
  const requests: string[] = []
  page.on('request', request => {
    const url = request.url()
    if (new URL(url).pathname.endsWith('/QniJapaneseFallback-Regular.otf')) requests.push(url)
  })
  await page.goto(`/#${encodeURIComponent(JSON.stringify({ cols }))}`)
  await waitForStartupReady(page, { waitForStateVector: true })
  return requests
}

for (const [label, cols] of [
  ['a Japanese flag label', [['Measure>結果'], ['X<結果']]],
  ['a double vertical line in a comment block label', [['{‖'], ['H'], ['}']]],
] as const) {
  test(`requests the Japanese fallback for ${label}`, async ({ page }) => {
    const requests = await openCircuit(page, cols)
    await expect.poll(() => requests.length).toBeGreaterThan(0)
  })
}

test('does not request the Japanese fallback for an ASCII-only circuit', async ({ page }) => {
  const requests = await openCircuit(page, [['{Measure'], ['Measure>result'], ['X<result'], ['}']])
  expect(requests).toHaveLength(0)
})
