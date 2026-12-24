const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const path = require('node:path')

const rootDir = path.join(__dirname, '..')
const hoverFramePath = path.join(rootDir, 'src', 'render', 'hover_frame.rs')
const circuitGatesPath = path.join(rootDir, 'src', 'render', 'circuit_gates.rs')
const palettePanelPath = path.join(rootDir, 'src', 'render', 'circuit_palette', 'panel.rs')

export {}

test('Display block host hover frames use zero-radius corners', async () => {
  const source = await fs.readFile(hoverFramePath, 'utf8')

  assert.match(source, /matches!\(\s*kind,\s*GateKind::ProbabilityDisplay\s*\|\s*GateKind::AmplitudeDisplay\s*\|\s*GateKind::DensityMatrixDisplay\s*\)[\s\S]*egui::CornerRadius::ZERO/)
})

test('Circuit gate hover rendering uses the shared hover frame radius', async () => {
  const source = await fs.readFile(circuitGatesPath, 'utf8')

  assert.match(source, /painter\.rect_stroke\([\s\S]*hover_frame_corner_radius\(gate\.kind\)/)
})

test('Palette hover rendering squares the display-block gap with the shared helper', async () => {
  const source = await fs.readFile(palettePanelPath, 'utf8')

  assert.match(source, /painter\.rect_filled\([\s\S]*hover_frame_corner_radius\(gate\)[\s\S]*painter\.rect_filled\([\s\S]*hover_frame_inner_corner_radius\(gate\)/)
})
