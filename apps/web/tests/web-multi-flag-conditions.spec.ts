import { expect, test } from '@playwright/test'
import { readStateVector, waitForStartupReady } from './support/web-spec-helpers'

test.use({ viewport: { width: 1000, height: 760 } })

function qecCircuitJson(errorWire: number) {
  const errCol: Array<string | number> = [1, 1, 1, 1, 1]
  errCol[errorWire] = 'X'
  return JSON.stringify({
    cols: [
      ['X', 1, 1, 1, 1],
      ['•', 'X', 'X', 1, 1],
      errCol,
      ['•', 1, 1, 'X', 1],
      [1, '•', 1, 'X', 'X'],
      [1, 1, '•', 1, 'X'],
      [1, 1, 1, 'Measure>s0', 'Measure>s1'],
      ['X<s0&!s1', 'X<s0&s1', 'X<!s0&s1'],
      ['•', 'X', 'X', 1, 1],
      ['Probability1', 1, 1, 1, 1],
    ],
  })
}

test('5-qubit dynamic bit-flip QEC recovers |1> on q0 for errors on q0, q1, and q2', async ({
  page,
}) => {
  for (const errorWire of [0, 1, 2]) {
    const json = qecCircuitJson(errorWire)
    await page.goto(`/#${encodeURIComponent(json)}`)
    await waitForStartupReady(page, { waitForStateVector: true })

    // Verify URL preserves multi-variable conditional tokens
    const cols = await page.evaluate(() =>
      JSON.parse(decodeURIComponent(location.hash.slice(1))).cols,
    )
    expect(cols[7]).toEqual(['X<s0&!s1', 'X<s0&s1', 'X<!s0&s1'])

    // Verify q0 (bit 0) is recovered to |1> with probability ~1.0 in the GPU state vector
    await expect
      .poll(async () => {
        const vec = (await readStateVector(page)) as number[]
        let prob1 = 0
        for (let i = 0; i < vec.length / 2; i++) {
          if ((i & 1) === 1) {
            const re = vec[2 * i]
            const im = vec[2 * i + 1]
            prob1 += re * re + im * im
          }
        }
        return prob1
      })
      .toBeGreaterThan(0.99)
  }
})
