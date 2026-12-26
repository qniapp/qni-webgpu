export {}

const { test } = require('node:test')
const assert = require('node:assert/strict')
const { getPaletteGateCenter } = require('../features/support/egui-helpers')
const { buildDragOperation } = require('../test-support/agent-visual-command')
const { UI_CONSTANTS } = require('../test-support/generated-ui-constants')

for (const { name, index, x, y, row } of [
  { name: 'ZParityControl', index: 31, x: 515, y: 196, row: 3 },
  { name: 'XParityControl', index: 32, x: 515, y: 100, row: 1 },
  { name: '|+>', index: 39, x: 659, y: 100, row: 1 },
  { name: '|->', index: 40, x: 707, y: 100, row: 1 },
  { name: '|i>', index: 41, x: 659, y: 148, row: 2 },
  { name: '|-i>', index: 42, x: 707, y: 148, row: 2 },
  { name: 'ZDetectControlReset', index: 26, x: 803, y: 196, row: 3 },
  { name: 'XDetector', index: 34, x: 755, y: 100, row: 1 },
  { name: 'YDetector', index: 35, x: 755, y: 148, row: 2 },
  { name: 'QFT', index: 22, x: 947, y: 148, row: 2 },
  { name: 'QFT†', index: 23, x: 995, y: 148, row: 2 },
  { name: 'Spacer', index: 21, x: 1053, y: 196, row: 3 },
  { name: 'postselect0', index: 27, x: 851, y: 196, row: 3 },
  { name: 'postselect1', index: 28, x: 899, y: 196, row: 3 },
  { name: 'postselect-plus', index: 29, x: 851, y: 100, row: 1 },
  { name: 'postselect-minus', index: 30, x: 899, y: 100, row: 1 },
  { name: 'postselect-i', index: 43, x: 851, y: 148, row: 2 },
  { name: 'postselect-minus-i', index: 44, x: 899, y: 148, row: 2 },
  { name: 'sqrtxdagger', index: 45, x: 275, y: 100, row: 1 },
  { name: 'sqrty', index: 46, x: 227, y: 148, row: 2 },
  { name: 'sqrtydagger', index: 47, x: 275, y: 148, row: 2 },
  { name: 'x^¼', index: 48, x: 323, y: 100, row: 1 },
  { name: 'x^-¼', index: 49, x: 371, y: 100, row: 1 },
  { name: 'y^¼', index: 50, x: 323, y: 148, row: 2 },
  { name: 'y^-¼', index: 51, x: 371, y: 148, row: 2 },
  { name: 'ypar', index: 52, x: 515, y: 148, row: 2 },
  { name: 'rxx', index: 53, x: 467, y: 100, row: 1 },
  { name: 'ryy', index: 54, x: 467, y: 148, row: 2 },
  { name: '•x', index: 55, x: 563, y: 100, row: 1 },
  { name: '◦x', index: 56, x: 611, y: 100, row: 1 },
  { name: '•y', index: 57, x: 563, y: 148, row: 2 },
  { name: '◦y', index: 58, x: 611, y: 148, row: 2 },
  { name: 'rev', index: 59, x: 947, y: 196, row: 3 },
  { name: 'PhaseGradient', index: 60, x: 995, y: 196, row: 3 },
  { name: 'XDetectControlReset', index: 61, x: 803, y: 100, row: 1 },
  { name: 'YDetectControlReset', index: 62, x: 803, y: 148, row: 2 },
]) {
  test(`palette helper locates ${name} on row ${row} at 1280 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, index), { x, y })
  })

  test(`semantic drag helper locates ${name} on row ${row} at 1280 px`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth: 1280, gate: name, wire: 'q0', slot: 1 }).from,
      { x, y })
  })
}

for (const [cssWidth, x] of [[1001, 352], [1025, 364]]) {
  test(`semantic drag helper matches Rust rounding at width ${cssWidth}`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth, gate: 'H', wire: 'q0', slot: 1 }).from,
      { x, y: 128 })
  })
}

test('semantic drag helper locates Spacer immediately left of the comment block', () => {
  assert.deepEqual(buildDragOperation({ cssWidth: 1280, gate: 'spacer', wire: 'q0', slot: 1 }).from,
    { x: 1053, y: 196 })
})

test('palette helper keeps gate 7 on the Z row of the Gates tab at 800 px', () => {
  assert.deepEqual(getPaletteGateCenter(800, 7), { x: 395, y: 224 })
})

test('palette helper keeps the right section in a fixed 3x3 grid beside the tabbed gates at 800 px', () => {
  assert.deepEqual(getPaletteGateCenter(800, 25), { x: 549, y: 176 })
})

test('semantic drag helper moves the drop target below the compact tabbed palette at 800 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 800, gate: 'H', wire: 'q0', slot: 0 }).to.y, UI_CONSTANTS.LINE_Y + 28)
})

test('semantic drag helper moves the drop target below the compact tabbed palette at 844 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 844, gate: 'H', wire: 'q0', slot: 0 }).to.y, UI_CONSTANTS.LINE_Y + 28)
})

test('palette helper locates the comment block right after Spacer in the right section', () => {
  assert.deepEqual(getPaletteGateCenter(1280, 63), { x: 1101, y: 196 })
})

for (const [index, x, y] of [
  [16, 1053, 100], [20, 1101, 100], [33, 1149, 100],
  [24, 1053, 148], [25, 1101, 148],
  [21, 1053, 196], [63, 1101, 196],
]) {
  test(`wide palette places right-side item ${index} at its concrete position`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, index), { x, y })
  })
}

test('Spacer is immediately left of the comment block', () => {
  const comment = getPaletteGateCenter(1280, 63)
  assert.deepEqual(getPaletteGateCenter(1280, 21), { x: comment.x - 48, y: comment.y })
})

test('Spacer starts the third row directly below Amplitude', () => {
  const amplitude = getPaletteGateCenter(1280, 24)
  assert.deepEqual(getPaletteGateCenter(1280, 21), { x: amplitude.x, y: amplitude.y + 48 })
})

test('palette content and panel dimensions at 1280 px', () => {
  const centers = Array.from({ length: 64 }, (_, index) => getPaletteGateCenter(1280, index))
  const width = Math.max(...centers.map(p => p.x)) - Math.min(...centers.map(p => p.x)) + 40
  const height = Math.max(...centers.map(p => p.y)) - Math.min(...centers.map(p => p.y)) + 40
  assert.deepEqual({ contentWidth: width, contentHeight: height, panelWidth: width + 32, panelHeight: height + 40 },
    { contentWidth: 1058, contentHeight: 136, panelWidth: 1090, panelHeight: 176 })
})

test('wide palette aligns X/Y/Z axes and multi-qubit columns', () => {
  assert.deepEqual([1, 2, 3, 36, 22].map(index => getPaletteGateCenter(1280, index)), [
    { x: 131, y: 100 }, { x: 131, y: 148 }, { x: 131, y: 196 }, { x: 947, y: 100 }, { x: 947, y: 148 },
  ])
})

for (const [cssWidth, positions] of [
  [640, [[421, 128], [469, 128], [517, 128], [421, 176], [469, 176], [421, 224], [469, 224]]],
  [800, [[501, 128], [549, 128], [597, 128], [501, 176], [549, 176], [501, 224], [549, 224]]],
] as const) {
  test(`right-side items use the fixed 3x3 tabbed grid at ${cssWidth} px`, () => {
    assert.deepEqual([16, 20, 33, 24, 25, 21, 63].map(index => getPaletteGateCenter(cssWidth, index)),
      positions.map(([x, y]) => ({ x, y })))
  })
}

test('compact tabbed palette keeps the circuit offset to 28 px at 640 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 640, gate: 'H', wire: 'q0', slot: 0 }).to.y,
    UI_CONSTANTS.LINE_Y + 28)
})
