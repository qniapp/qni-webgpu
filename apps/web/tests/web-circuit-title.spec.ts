import { expect, test } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

// Issue #59: qni circuit JSON may carry a root `title`, which qni shows as
// the page title and keeps in the circuit URL.
const titledHash = (json: string): string => `/#${encodeURIComponent(json)}`

test('circuit title from the URL names the page', async ({ page }) => {
  await page.goto(titledHash('{"cols":[["H"]],"title":"Superdense Coding"}'))
  await waitForStartupReady(page)

  await expect(page).toHaveTitle('Superdense Coding')
})

test('circuit without a title keeps the app name as the page title', async ({ page }) => {
  await page.goto(titledHash('{"cols":[["H"]]}'))
  await waitForStartupReady(page)

  await expect(page).toHaveTitle('Qni')
})

test('circuit URL keeps the trimmed title after the cols', async ({ page }) => {
  await page.goto(titledHash('{"title":"  Superdense Coding ","cols":[["H"]]}'))
  await waitForStartupReady(page)

  await expect.poll(() => decodeURIComponent(new URL(page.url()).hash))
    .toBe('#{"cols":[["H"]],"title":"Superdense Coding"}')
})

test('toolbar clear drops the circuit title like qni', async ({ page }) => {
  await page.goto(titledHash('{"cols":[["H"]],"title":"Bell"}'))
  await waitForStartupReady(page)
  const clearRect = await page.evaluate(() => {
    const raw = (window as any).__qniToolbarClearGeometryJson
    return typeof raw === 'string' ? JSON.parse(raw) : null
  })
  expect(clearRect).not.toBeNull()
  await page.locator('#egui-canvas').click({
    position: {
      x: (clearRect.left + clearRect.right) / 2,
      y: (clearRect.top + clearRect.bottom) / 2,
    },
  })

  await expect(page).toHaveTitle('Qni')
})

test('Japanese circuit title from URL populates page title, URL, and My Circuits name', async ({ page }) => {
  const payload = '{"cols":[["H"],["•","X"]],"title":"グローバー"}'
  await page.goto(titledHash(payload))
  await waitForStartupReady(page)

  await expect(page).toHaveTitle('グローバー')
  await expect.poll(() => decodeURIComponent(new URL(page.url()).hash))
    .toBe(`#${payload}`)
  const activeName = await page.evaluate(() => {
    const getter = (window as any).__qniCircuitPickerSnapshot
    if (typeof getter !== 'function') return null
    const snapshot = JSON.parse(getter())
    return snapshot.entries.find((e: any) => e.id === snapshot.active_id)?.name ?? null
  })
  expect(activeName).toBe('グローバー')
})
