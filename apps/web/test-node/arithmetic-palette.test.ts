import { test } from 'node:test'
import assert from 'node:assert/strict'
import { getPaletteGateCenter } from '../features/support/egui-helpers'
import { buildDragOperation, getGateIndex } from '../test-support/agent-visual-command'

for (const [id, x, y, token] of [[38, 491, 196, 'rzz'], [36, 923, 100, 'inc'], [37, 971, 100, 'dec']] as const) {
  test(`${token} palette helper occupies its xyz cell at 1280 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, id), { x, y })
  })
  test(`${token} semantic drag starts on its xyz cell at 1280 px`, () => {
    assert.deepEqual(buildDragOperation({ gate: token, wire: 'q0', slot: '0', cssWidth: 1280 }).from,
      { x, y })
  })
  test(`${token} resolves to its stable palette id`, () => {
    assert.equal(getGateIndex(token), id)
  })
}

for (const [id, token, category, x, y] of [
  [38, 'rzz', 'rotation', 351, 224],
  [36, 'inc', 'advanced', 303, 128],
  [37, 'dec', 'advanced', 351, 128],
] as const) {
  test(`${token} palette helper occupies its compact tab at 1000 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1000, id, category), { x, y })
  })
}
