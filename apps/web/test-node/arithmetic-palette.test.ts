import { test } from 'node:test'
import assert from 'node:assert/strict'
import { getPaletteGateCenter } from '../features/support/egui-helpers'
import { buildDragOperation, getGateIndex } from '../test-support/agent-visual-command'

for (const [id, x, token] of [[38, 731, 'rzz'], [36, 779, 'inc'], [37, 827, 'dec']] as const) {
  test(`${token} palette helper occupies the first row at 1280 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, id), { x, y: 100 })
  })
  test(`${token} semantic drag starts on the first row at 1280 px`, () => {
    assert.deepEqual(buildDragOperation({ gate: token, wire: 'q0', slot: '0', cssWidth: 1280 }).from,
      { x, y: 100 })
  })
  test(`${token} resolves to its stable palette id`, () => {
    assert.equal(getGateIndex(token), id)
  })
}

for (const [id, token, category, x, y] of [
  [38, 'rzz', 'rotation', 471, 128],
  [36, 'inc', 'advanced', 279, 128],
  [37, 'dec', 'advanced', 327, 128],
] as const) {
  test(`${token} palette helper occupies its compact tab at 1000 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1000, id, category), { x, y })
  })
}
