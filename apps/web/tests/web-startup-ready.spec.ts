import { expect, test } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

test('startup ready flag waits for the first painted frame', async ({ page }) => {
  await page.goto('/')
  await waitForStartupReady(page)

  const toolbarPainted = await page.evaluate(() => {
    const globalScope: unknown = window
    if (typeof globalScope !== 'object' || globalScope === null) return false
    if (!('__qniToolbarDuplicateGeometryJson' in globalScope)) return false
    return typeof globalScope.__qniToolbarDuplicateGeometryJson === 'string'
  })

  expect(toolbarPainted).toBe(true)
})

test('standalone text agent input keeps autofocus', async ({ page }) => {
  await page.goto('/')
  await waitForStartupReady(page)

  const autofocus = await page.locator('body > input').evaluate(input => (input as HTMLInputElement).autofocus)

  expect(autofocus).toBe(true)
})
