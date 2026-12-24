export {}

const { test } = require('node:test')
const assert = require('node:assert/strict')
const { getPaletteGateCenter } = require('../features/support/egui-helpers')
const { buildDragOperation } = require('../test-support/agent-visual-command')
const { UI_CONSTANTS } = require('../test-support/generated-ui-constants')

// Flat gate IDs stay stable when a new entry is inserted into a palette row.
for (const { name, index, x, y, row } of [
  { name: 'ZParityControl', index: 31, x: 207, y: 148, row: 2 },
  { name: 'XParityControl', index: 32, x: 255, y: 148, row: 2 },
  { name: 'ZDetectControlReset', index: 26, x: 447, y: 148, row: 2 },
  { name: 'XDetector', index: 34, x: 63, y: 196, row: 3 },
  { name: 'YDetector', index: 35, x: 111, y: 196, row: 3 },
  { name: 'QFT', index: 22, x: 159, y: 196, row: 3 },
  { name: 'QFT†', index: 23, x: 207, y: 196, row: 3 },
  { name: 'Spacer', index: 21, x: 841, y: 196, row: 3 },
  { name: 'postselect0', index: 27, x: 255, y: 196, row: 3 },
  { name: 'postselect1', index: 28, x: 303, y: 196, row: 3 },
  { name: 'postselect-plus', index: 29, x: 351, y: 196, row: 3 },
  { name: 'postselect-minus', index: 30, x: 399, y: 196, row: 3 },
]) {
  test(`palette helper locates ${name} on row ${row} at 1000 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1000, index), { x, y })
  })

  test(`semantic drag helper locates ${name} on row ${row} at 1000 px`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth: 1000, gate: name, wire: 'q0', slot: 1 }).from,
      { x, y })
  })
}

for (const [cssWidth, x] of [[1001, 64], [1025, 76]]) {
  test(`semantic drag helper matches Rust rounding at width ${cssWidth}`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth, gate: 'H', wire: 'q0', slot: 1 }).from,
      { x, y: 100 })
  })
}

test('semantic drag helper locates Spacer immediately left of the comment block', () => {
  assert.deepEqual(buildDragOperation({ cssWidth: 1000, gate: 'spacer', wire: 'q0', slot: 1 }).from,
    { x: 841, y: 196 })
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
  assert.deepEqual(getPaletteGateCenter(1000, 39), { x: 889, y: 196 })
})

// 表示と、見た目のための指示（注釈や空きマス）は右側に置く。
for (const [index, x, y] of [
  [16, 981, 100], [20, 1029, 100], [33, 1077, 100], [24, 1125, 100],
  [25, 981, 148], [21, 1029, 148], [39, 1077, 148],
]) {
  test(`wide palette places right-side item ${index} at its concrete position`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, index), { x, y })
  })
}

test('Spacer is immediately left of the comment block', () => {
  const comment = getPaletteGateCenter(1280, 39)
  assert.deepEqual(getPaletteGateCenter(1280, 21), { x: comment.x - 48, y: comment.y })
})

test('Spacer is immediately right of Density without an empty slot between them', () => {
  const density = getPaletteGateCenter(1280, 25)
  assert.deepEqual(getPaletteGateCenter(1280, 21), { x: density.x + 48, y: density.y })
})

for (const [cssWidth, contentWidth, contentHeight, panelWidth, panelHeight] of [
  [1280, 1010, 88, 1042, 128],
  [1000, 914, 136, 946, 176],
]) {
  test(`palette content and panel dimensions at ${cssWidth} px`, () => {
    const centers = Array.from({ length: 40 }, (_, index) => getPaletteGateCenter(cssWidth, index))
    const width = Math.max(...centers.map(p => p.x)) - Math.min(...centers.map(p => p.x)) + 40
    const height = Math.max(...centers.map(p => p.y)) - Math.min(...centers.map(p => p.y)) + 40
    assert.deepEqual({ contentWidth: width, contentHeight: height, panelWidth: width + 32, panelHeight: height + 40 },
      { contentWidth, contentHeight, panelWidth, panelHeight })
  })
}

test('wide palette keeps the first gates and arithmetic positions unchanged', () => {
  assert.deepEqual([0, 38, 37, 13, 26].map(index => getPaletteGateCenter(1280, index)), [
    { x: 155, y: 100 }, { x: 779, y: 100 }, { x: 875, y: 100 }, { x: 155, y: 148 }, { x: 539, y: 148 },
  ])
})

// 表示と、見た目のための指示（注釈や空きマス）は狭い横幅でも 4x2 固定でタブ行の下に並ぶ。
for (const [cssWidth, positions] of [
  [640, [[397, 128], [445, 128], [493, 128], [541, 128], [397, 176], [445, 176], [493, 176]]],
  [800, [[477, 128], [525, 128], [573, 128], [621, 128], [477, 176], [525, 176], [573, 176]]],
] as const) {
  test(`right-side items use the fixed 4x2 tabbed grid at ${cssWidth} px`, () => {
    assert.deepEqual([16, 20, 33, 24, 25, 21, 39].map(index => getPaletteGateCenter(cssWidth, index)),
      positions.map(([x, y]) => ({ x, y })))
  })
}

test('compact tabbed palette keeps the circuit offset to 28 px at 640 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 640, gate: 'H', wire: 'q0', slot: 0 }).to.y,
    UI_CONSTANTS.LINE_Y + 28)
})
