import { expect, test, type Page } from '@playwright/test'
import { waitForStartupReady } from './support/web-spec-helpers'

test.use({ viewport: { width: 900, height: 640 } })

interface LayoutRect {
  left: number
  top: number
  right: number
  bottom: number
}

interface HorizontalScrollLayout {
  scroll: number
  maxScroll: number
  track: LayoutRect
  thumb: LayoutRect
  leftButton: LayoutRect | null
  rightButton: LayoutRect | null
}

async function readHorizontalScroll(page: Page): Promise<HorizontalScrollLayout | null> {
  return page.evaluate(() => {
    const raw = (window as unknown as { __qniLayoutJson?: string }).__qniLayoutJson || '{}'
    return JSON.parse(raw).horizontalScroll ?? null
  })
}

function centerOf(rect: LayoutRect): [number, number] {
  return [(rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2]
}

test('narrow circuit shows no horizontal scroll affordance', async ({ page }) => {
  const narrow = JSON.stringify({ cols: [['H', 1], ['•', 'X']] })
  await page.goto(`/#${encodeURIComponent(narrow)}`)
  await waitForStartupReady(page, { waitForStateVector: true })

  const hs = await readHorizontalScroll(page)
  expect(hs).toBeNull()
})

test('wide circuit shows bottom scrollbar and chevron buttons that scroll cleanly', async ({
  page,
}) => {
  const cols = Array.from({ length: 24 }, (_, idx) =>
    idx % 2 === 0 ? ['H', 'X', 'Z'] : ['•', 'X', 1]
  )
  await page.goto(`/#${encodeURIComponent(JSON.stringify({ cols }))}`)
  await waitForStartupReady(page, { waitForStateVector: true })

  const initial = await readHorizontalScroll(page)
  expect(initial).not.toBeNull()
  expect(initial!.maxScroll).toBeGreaterThan(200)
  expect(initial!.scroll).toBeLessThan(1)
  expect(initial!.leftButton).toBeNull()
  expect(initial!.rightButton).not.toBeNull()

  // Click the right chevron button to smooth-scroll right
  const [rx, ry] = centerOf(initial!.rightButton!)
  await page.mouse.click(rx, ry)
  await expect.poll(async () => (await readHorizontalScroll(page))?.scroll ?? 0).toBeGreaterThan(
    150
  )

  const afterChevron = await readHorizontalScroll(page)
  expect(afterChevron!.leftButton).not.toBeNull()

  // Click near the right end of the scrollbar track to jump to the end
  const track = afterChevron!.track
  await page.mouse.click(track.right - 6, (track.top + track.bottom) / 2)
  await expect
    .poll(async () => {
      const state = await readHorizontalScroll(page)
      return state ? state.maxScroll - state.scroll : 999
    })
    .toBeLessThan(2)

  const atEnd = await readHorizontalScroll(page)
  expect(atEnd!.rightButton).toBeNull()
  expect(atEnd!.leftButton).not.toBeNull()

  // Drag the thumb back to the left edge
  const [tx, ty] = centerOf(atEnd!.thumb)
  await page.mouse.move(tx, ty)
  await page.mouse.down()
  await page.mouse.move(atEnd!.track.left + 4, ty, { steps: 10 })
  await page.mouse.up()

  await expect.poll(async () => (await readHorizontalScroll(page))?.scroll ?? 999).toBeLessThan(2)
  const backAtStart = await readHorizontalScroll(page)
  expect(backAtStart!.leftButton).toBeNull()
  expect(backAtStart!.rightButton).not.toBeNull()
})
