export {}

const { test } = require('node:test')
const assert = require('node:assert/strict')
const { getPaletteGateCenter } = require('../features/support/egui-helpers')
const { buildDragOperation } = require('../test-support/agent-visual-command')
const { UI_CONSTANTS } = require('../test-support/generated-ui-constants')

for (const { name, index, x, y, row } of [
  { name: 'ZParityControl', index: 31, x: 251, y: 148, row: 2 },
  { name: 'XParityControl', index: 32, x: 299, y: 148, row: 2 },
  { name: '|+>', index: 39, x: 443, y: 148, row: 2 },
  { name: '|->', index: 40, x: 491, y: 148, row: 2 },
  { name: '|i>', index: 41, x: 539, y: 148, row: 2 },
  { name: '|-i>', index: 42, x: 587, y: 148, row: 2 },
  { name: 'ZDetectControlReset', index: 26, x: 683, y: 148, row: 2 },
  { name: 'XDetector', index: 34, x: 731, y: 148, row: 2 },
  { name: 'YDetector', index: 35, x: 779, y: 148, row: 2 },
  { name: 'QFT', index: 22, x: 875, y: 100, row: 1 },
  { name: 'QFT†', index: 23, x: 923, y: 100, row: 1 },
  { name: 'Spacer', index: 21, x: 1077, y: 148, row: 2 },
  { name: 'postselect0', index: 27, x: 827, y: 148, row: 2 },
  { name: 'postselect1', index: 28, x: 875, y: 148, row: 2 },
  { name: 'postselect-plus', index: 29, x: 923, y: 148, row: 2 },
  { name: 'postselect-minus', index: 30, x: 971, y: 148, row: 2 },
]) {
  test(`palette helper locates ${name} on row ${row} at 1280 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, index), { x, y })
  })

  test(`semantic drag helper locates ${name} on row ${row} at 1280 px`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth: 1280, gate: name, wire: 'q0', slot: 1 }).from,
      { x, y })
  })
}

for (const [cssWidth, x] of [[1001, 280], [1025, 292]]) {
  test(`semantic drag helper matches Rust rounding at width ${cssWidth}`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth, gate: 'H', wire: 'q0', slot: 1 }).from,
      { x, y: 128 })
  })
}

test('semantic drag helper locates Spacer immediately left of the comment block', () => {
  assert.deepEqual(buildDragOperation({ cssWidth: 1280, gate: 'spacer', wire: 'q0', slot: 1 }).from,
    { x: 1077, y: 148 })
})

test('palette helper keeps gate 7 on the second row of the Basic tab at 800 px', () => {
  assert.deepEqual(getPaletteGateCenter(800, 7), { x: 227, y: 176 })
})

test('palette helper keeps the right section in a fixed 4x2 grid beside the tabbed gates at 800 px', () => {
  assert.deepEqual(getPaletteGateCenter(800, 25), { x: 477, y: 176 })
})

test('semantic drag helper moves the drop target below the compact tabbed palette at 800 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 800, gate: 'H', wire: 'q0', slot: 0 }).to.y, UI_CONSTANTS.LINE_Y + 28)
})

test('semantic drag helper moves the drop target below the compact tabbed palette at 844 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 844, gate: 'H', wire: 'q0', slot: 0 }).to.y, UI_CONSTANTS.LINE_Y + 28)
})

test('palette helper locates the comment block right after Spacer in the right section', () => {
  assert.deepEqual(getPaletteGateCenter(1280, 43), { x: 1125, y: 148 })
})

for (const [index, x, y] of [
  [16, 1029, 100], [20, 1077, 100], [33, 1125, 100], [24, 1173, 100],
  [25, 1029, 148], [21, 1077, 148], [43, 1125, 148],
]) {
  test(`wide palette places right-side item ${index} at its concrete position`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, index), { x, y })
  })
}

test('Spacer is immediately left of the comment block', () => {
  const comment = getPaletteGateCenter(1280, 43)
  assert.deepEqual(getPaletteGateCenter(1280, 21), { x: comment.x - 48, y: comment.y })
})

test('Spacer is immediately right of Density without an empty slot between them', () => {
  const density = getPaletteGateCenter(1280, 25)
  assert.deepEqual(getPaletteGateCenter(1280, 21), { x: density.x + 48, y: density.y })
})

test('palette content and panel dimensions at 1280 px', () => {
  const centers = Array.from({ length: 44 }, (_, index) => getPaletteGateCenter(1280, index))
  const width = Math.max(...centers.map(p => p.x)) - Math.min(...centers.map(p => p.x)) + 40
  const height = Math.max(...centers.map(p => p.y)) - Math.min(...centers.map(p => p.y)) + 40
  assert.deepEqual({ contentWidth: width, contentHeight: height, panelWidth: width + 32, panelHeight: height + 40 },
    { contentWidth: 1106, contentHeight: 88, panelWidth: 1138, panelHeight: 128 })
})

test('wide palette keeps the first gates and arithmetic positions aligned', () => {
  assert.deepEqual([0, 38, 37, 13, 26].map(index => getPaletteGateCenter(1280, index)), [
    { x: 107, y: 100 }, { x: 731, y: 100 }, { x: 827, y: 100 }, { x: 107, y: 148 }, { x: 683, y: 148 },
  ])
})

for (const [cssWidth, positions] of [
  [640, [[397, 128], [445, 128], [493, 128], [541, 128], [397, 176], [445, 176], [493, 176]]],
  [800, [[477, 128], [525, 128], [573, 128], [621, 128], [477, 176], [525, 176], [573, 176]]],
] as const) {
  test(`right-side items use the fixed 4x2 tabbed grid at ${cssWidth} px`, () => {
    assert.deepEqual([16, 20, 33, 24, 25, 21, 43].map(index => getPaletteGateCenter(cssWidth, index)),
      positions.map(([x, y]) => ({ x, y })))
  })
}

test('compact tabbed palette keeps the circuit offset to 28 px at 640 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 640, gate: 'H', wire: 'q0', slot: 0 }).to.y,
    UI_CONSTANTS.LINE_Y + 28)
})
