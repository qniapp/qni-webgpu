export {}

const { test } = require('node:test')
const assert = require('node:assert/strict')
const { getPaletteGateCenter } = require('../features/support/egui-helpers')
const { buildDragOperation } = require('../test-support/agent-visual-command')
const { UI_CONSTANTS } = require('../test-support/generated-ui-constants')

for (const { name, index, x, y, row } of [
  { name: 'ZParityControl', index: 31, x: 520, y: 196, row: 3 },
  { name: 'XParityControl', index: 32, x: 520, y: 100, row: 1 },
  { name: '|+>', index: 39, x: 664, y: 100, row: 1 },
  { name: '|->', index: 40, x: 712, y: 100, row: 1 },
  { name: '|i>', index: 41, x: 664, y: 148, row: 2 },
  { name: '|-i>', index: 42, x: 712, y: 148, row: 2 },
  { name: 'ZDetectControlReset', index: 26, x: 808, y: 196, row: 3 },
  { name: 'XDetector', index: 34, x: 760, y: 100, row: 1 },
  { name: 'YDetector', index: 35, x: 760, y: 148, row: 2 },
  { name: 'QFT', index: 22, x: 952, y: 148, row: 2 },
  { name: 'QFT†', index: 23, x: 1000, y: 148, row: 2 },
  { name: 'Spacer', index: 21, x: 1048, y: 196, row: 3 },
  { name: 'postselect0', index: 27, x: 856, y: 196, row: 3 },
  { name: 'postselect1', index: 28, x: 904, y: 196, row: 3 },
  { name: 'postselect-plus', index: 29, x: 856, y: 100, row: 1 },
  { name: 'postselect-minus', index: 30, x: 904, y: 100, row: 1 },
  { name: 'postselect-i', index: 43, x: 856, y: 148, row: 2 },
  { name: 'postselect-minus-i', index: 44, x: 904, y: 148, row: 2 },
  { name: 'sqrtxdagger', index: 45, x: 280, y: 100, row: 1 },
  { name: 'sqrty', index: 46, x: 232, y: 148, row: 2 },
  { name: 'sqrtydagger', index: 47, x: 280, y: 148, row: 2 },
  { name: 'x^¼', index: 48, x: 328, y: 100, row: 1 },
  { name: 'x^-¼', index: 49, x: 376, y: 100, row: 1 },
  { name: 'y^¼', index: 50, x: 328, y: 148, row: 2 },
  { name: 'y^-¼', index: 51, x: 376, y: 148, row: 2 },
  { name: 'ypar', index: 52, x: 520, y: 148, row: 2 },
  { name: 'rxx', index: 53, x: 472, y: 100, row: 1 },
  { name: 'ryy', index: 54, x: 472, y: 148, row: 2 },
  { name: '•x', index: 55, x: 568, y: 100, row: 1 },
  { name: '◦x', index: 56, x: 616, y: 100, row: 1 },
  { name: '•y', index: 57, x: 568, y: 148, row: 2 },
  { name: '◦y', index: 58, x: 616, y: 148, row: 2 },
  { name: 'rev', index: 59, x: 952, y: 196, row: 3 },
  { name: 'PhaseGradient', index: 60, x: 1000, y: 196, row: 3 },
  { name: 'XDetectControlReset', index: 61, x: 808, y: 100, row: 1 },
  { name: 'YDetectControlReset', index: 62, x: 808, y: 148, row: 2 },
]) {
  test(`palette helper locates ${name} on row ${row} at 1280 px`, () => {
    assert.deepEqual(getPaletteGateCenter(1280, index), { x, y })
  })

  test(`semantic drag helper locates ${name} on row ${row} at 1280 px`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth: 1280, gate: name, wire: 'q0', slot: 1 }).from,
      { x, y })
  })
}

for (const [cssWidth, x] of [[1001, 381], [1025, 393]]) {
  test(`semantic drag helper matches Rust rounding at width ${cssWidth}`, () => {
    assert.deepEqual(buildDragOperation({ cssWidth, gate: 'H', wire: 'q0', slot: 1 }).from,
      { x, y: 128 })
  })
}

test('semantic drag helper locates Spacer immediately left of the comment block', () => {
  assert.deepEqual(buildDragOperation({ cssWidth: 1280, gate: 'spacer', wire: 'q0', slot: 1 }).from,
    { x: 1048, y: 196 })
})

test('palette helper keeps gate 7 on the Z row of the Gates tab at 800 px', () => {
  assert.deepEqual(getPaletteGateCenter(800, 7), { x: 424, y: 224 })
})

test('palette helper places Density in the Display tab at 800 px', () => {
  assert.deepEqual(getPaletteGateCenter(800, 25, 'display'), { x: 280, y: 176 })
})

test('semantic drag helper moves the drop target below the compact tabbed palette at 800 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 800, gate: 'H', wire: 'q0', slot: 0 }).to.y, UI_CONSTANTS.LINE_Y + 28)
})

test('semantic drag helper moves the drop target below the compact tabbed palette at 844 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 844, gate: 'H', wire: 'q0', slot: 0 }).to.y, UI_CONSTANTS.LINE_Y + 28)
})

test('palette helper locates the comment block right after Spacer in the right section', () => {
  assert.deepEqual(getPaletteGateCenter(1280, 63), { x: 1096, y: 196 })
})

for (const [index, x, y] of [
  [16, 1048, 100], [20, 1096, 100], [33, 1144, 100],
  [24, 1048, 148], [25, 1096, 148],
  [21, 1048, 196], [63, 1096, 196],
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
    { contentWidth: 1048, contentHeight: 136, panelWidth: 1080, panelHeight: 176 })
})

test('wide palette aligns X/Y/Z axes and multi-qubit columns', () => {
  assert.deepEqual([1, 2, 3, 36, 22].map(index => getPaletteGateCenter(1280, index)), [
    { x: 136, y: 100 }, { x: 136, y: 148 }, { x: 136, y: 196 }, { x: 952, y: 100 }, { x: 952, y: 148 },
  ])
})

for (const [cssWidth, positions] of [
  [640, [[152, 128], [200, 128], [248, 128], [152, 176], [200, 176], [152, 224], [200, 224]]],
  [800, [[232, 128], [280, 128], [328, 128], [232, 176], [280, 176], [232, 224], [280, 224]]],
] as const) {
  test(`display items use the 3x3 Display tab grid at ${cssWidth} px`, () => {
    assert.deepEqual([16, 20, 33, 24, 25, 21, 63].map(index => getPaletteGateCenter(cssWidth, index, 'display')),
      positions.map(([x, y]) => ({ x, y })))
  })
}

test('compact tabbed palette keeps the circuit offset to 28 px at 640 px', () => {
  assert.equal(buildDragOperation({ cssWidth: 640, gate: 'H', wire: 'q0', slot: 0 }).to.y,
    UI_CONSTANTS.LINE_Y + 28)
})
