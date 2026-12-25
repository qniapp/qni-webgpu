import { expect, test } from '@playwright/test'

const WATCHDOG_MS = 1_000

test('startup that stalls once recovers on the automatic reload', async ({ page }) => {
  await page.addInitScript((watchdogMs: number) => {
    const retry = sessionStorage.getItem('qniStartupRetry') !== null
    Reflect.set(window, '__qniStartupWatchdogMs', retry ? 15_000 : watchdogMs)
    if (!navigator.gpu || retry) return
    Object.defineProperty(navigator.gpu, 'requestAdapter', {
      configurable: true,
      value: () => new Promise(() => {}),
    })
  }, WATCHDOG_MS)

  await page.goto('/')

  await page.waitForFunction(() => window.__eguiReady === true, null, { timeout: 30_000 })

  await expect(page.getByTestId('webgpu-error')).toBeHidden()
})

test('startup that keeps stalling surfaces the error after the reload', async ({ page }) => {
  await page.addInitScript((watchdogMs: number) => {
    Reflect.set(window, '__qniStartupWatchdogMs', watchdogMs)
    if (!navigator.gpu) return
    Object.defineProperty(navigator.gpu, 'requestAdapter', {
      configurable: true,
      value: () => new Promise(() => {}),
    })
  }, WATCHDOG_MS)

  await page.goto('/')

  await page.getByTestId('webgpu-error').waitFor({ state: 'visible', timeout: 30_000 })
  await expect(page.getByTestId('webgpu-error').locator('h1')).toHaveText('No GPU access.', {
    timeout: 30_000,
  })
})

test('slow but successful startup clears the watchdog error', async ({ page }) => {
  await page.addInitScript((watchdogMs: number) => {
    Reflect.set(window, '__qniStartupWatchdogMs', watchdogMs)
    sessionStorage.setItem('qniStartupRetry', 'test')
    if (!navigator.gpu) return
    const requestAdapter = navigator.gpu.requestAdapter.bind(navigator.gpu)
    Object.defineProperty(navigator.gpu, 'requestAdapter', {
      configurable: true,
      value: async (options?: GPURequestAdapterOptions) => {
        await new Promise((resolve) => setTimeout(resolve, watchdogMs * 3))
        return requestAdapter(options)
      },
    })
  }, WATCHDOG_MS)

  await page.goto('/')
  await page.waitForFunction(() => window.__eguiReady === true, null, { timeout: 30_000 })

  const recovered = await page.evaluate(() => ({
    error: window.__eguiError ?? null,
    screenHidden: document.getElementById('app-status')?.hidden,
  }))

  expect(recovered).toEqual({ error: null, screenHidden: true })
})

test('startup that stalls without sessionStorage surfaces the error without reloading', async ({ page }) => {
  await page.addInitScript((watchdogMs: number) => {
    Reflect.set(window, '__qniStartupWatchdogMs', watchdogMs)
    Object.defineProperty(window, 'sessionStorage', {
      configurable: true,
      get: () => {
        throw new DOMException('The operation is insecure.', 'SecurityError')
      },
    })
    if (!navigator.gpu) return
    Object.defineProperty(navigator.gpu, 'requestAdapter', {
      configurable: true,
      value: () => new Promise(() => {}),
    })
  }, WATCHDOG_MS)

  let loads = 0
  page.on('load', () => {
    loads += 1
  })

  await page.goto('/')
  await page.getByTestId('webgpu-error').waitFor({ state: 'visible', timeout: 30_000 })
  await page.waitForTimeout(WATCHDOG_MS * 3)

  expect(loads).toBe(1)
  await expect(page.getByTestId('webgpu-error')).toBeVisible()
})
