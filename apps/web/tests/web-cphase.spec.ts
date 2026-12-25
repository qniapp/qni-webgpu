import { expect, test, type BrowserContext } from '@playwright/test'
import { readStateVector, waitForStartupReady } from './support/web-spec-helpers'

test.use({ viewport: { width: 1280, height: 800 } })

const PLUS3 = '["H","H","H"]'
const circuit = (...cols: string[]): string => `{"cols":[${[PLUS3, ...cols].join(',')}]}`

const stateVectorOf = async (context: BrowserContext, json: string): Promise<number[]> => {
  const page = await context.newPage()
  try {
    await page.goto(`/#${encodeURIComponent(json)}`)
    await waitForStartupReady(page, { waitForStateVector: true })
    await page.mouse.click(170 + 56 * (JSON.parse(json).cols.length - 1), 224)
    await page.mouse.move(1000, 450)
    return (await readStateVector(page) as number[]).map((value) => Math.round(value * 1e4) / 1e4 || 0)
  } finally {
    await page.close()
  }
}

const cases: { name: string; phases: string; controlled: string[] }[] = [
  {
    name: 'two same-angle P gates act as the tutorial CPHASE',
    phases: '["P(π_4)",1,"P(π_4)"]',
    controlled: ['["•",1,"P(π_4)"]'],
  },
  {
    name: 'three same-angle P gates act as CCPHASE',
    phases: '["P(π_4)","P(π_4)","P(π_4)"]',
    controlled: ['["•","•","P(π_4)"]'],
  },
  {
    name: 'a control joins the CPHASE condition',
    phases: '["P(π_4)","•","P(π_4)"]',
    controlled: ['["•","•","P(π_4)"]'],
  },
  {
    name: 'an anti-control joins the CPHASE condition',
    phases: '["P(π_4)","◦","P(π_4)"]',
    controlled: ['["•","◦","P(π_4)"]'],
  },
  {
    name: 'P gates of different angles form separate groups',
    phases: '["P(π_4)","P(π_2)","P(π_4)"]',
    controlled: ['["•",1,"P(π_4)"]', '[1,"P(π_2)"]'],
  },
  {
    name: 'two P(π) gates act as CZ',
    phases: '["P(π)","P(π)"]',
    controlled: ['["•","•"]'],
  },
]

for (const { name, phases, controlled } of cases) {
  test(name, async ({ context }) => {
    const expected = await stateVectorOf(context, circuit(...controlled))

    expect(await stateVectorOf(context, circuit(phases))).toEqual(expected)
  })
}

test('CPHASE changes only the |101⟩ and |111⟩ amplitudes', async ({ context }) => {
  const s = Math.round(1e4 / Math.sqrt(8)) / 1e4
  const r = 0.25
  const expected = [s, 0, s, 0, s, 0, s, 0, s, 0, r, r, s, 0, r, r]

  expect(await stateVectorOf(context, circuit('["P(π_4)",1,"P(π_4)"]'))).toEqual(expected)
})
