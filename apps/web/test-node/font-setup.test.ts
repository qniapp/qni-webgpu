const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')

const root = path.resolve(__dirname, '..')
const fontSource = fs.readFileSync(path.join(root, 'src/japanese_font.rs'), 'utf8')
const popupAtlasSource = fs.readFileSync(path.join(root, 'build_support/glyph_atlases.rs'), 'utf8')
const geistMonoPath = path.join(root, 'assets/subsets/GeistMono-Regular.ttf')
const geistMonoBytes = fs.readFileSync(geistMonoPath)
const symbolFallbackPath = path.join(root, 'assets/subsets/QniSymbolFallback-Regular.ttf')
const symbolFallbackBytes = fs.readFileSync(symbolFallbackPath)
const japaneseFallbackPath = path.join(root, 'assets/QniJapaneseFallback-Regular.otf')
const japaneseFallbackBytes = fs.readFileSync(japaneseFallbackPath)
const uiJaPath = path.join(root, 'assets/subsets/QniUiJa-Regular.otf')
const uiJaBytes = fs.readFileSync(uiJaPath)
const uiZhPath = path.join(root, 'assets/subsets/QniUiZh-Regular.otf')
const uiZhBytes = fs.readFileSync(uiZhPath)

type TableMap = Map<string, { offset: number; length: number }>

const readU16 = (bytes: Buffer, offset: number): number => bytes.readUInt16BE(offset)
const readI16 = (bytes: Buffer, offset: number): number => bytes.readInt16BE(offset)
const readU32 = (bytes: Buffer, offset: number): number => bytes.readUInt32BE(offset)

const readTables = (bytes: Buffer): TableMap => {
  const numTables = readU16(bytes, 4)
  const tables: TableMap = new Map()
  for (let index = 0; index < numTables; index += 1) {
    const record = 12 + index * 16
    const tag = bytes.toString('ascii', record, record + 4)
    tables.set(tag, {
      offset: readU32(bytes, record + 8),
      length: readU32(bytes, record + 12),
    })
  }
  return tables
}

const format4HasCodePoint = (bytes: Buffer, table: number, codePoint: number): boolean => {
  const segCount = readU16(bytes, table + 6) / 2
  const endCode = table + 14
  const startCode = endCode + segCount * 2 + 2
  const idDelta = startCode + segCount * 2
  const idRangeOffset = idDelta + segCount * 2
  for (let segment = 0; segment < segCount; segment += 1) {
    const end = readU16(bytes, endCode + segment * 2)
    if (codePoint > end) {
      continue
    }
    const start = readU16(bytes, startCode + segment * 2)
    if (codePoint < start) {
      return false
    }
    const rangeOffsetPos = idRangeOffset + segment * 2
    const rangeOffset = readU16(bytes, rangeOffsetPos)
    if (rangeOffset === 0) {
      return ((codePoint + readI16(bytes, idDelta + segment * 2)) & 0xffff) !== 0
    }
    const glyphOffset = rangeOffsetPos + rangeOffset + (codePoint - start) * 2
    return glyphOffset + 2 <= bytes.length && readU16(bytes, glyphOffset) !== 0
  }
  return false
}

const format12HasCodePoint = (bytes: Buffer, table: number, codePoint: number): boolean => {
  const groups = readU32(bytes, table + 12)
  for (let index = 0; index < groups; index += 1) {
    const group = table + 16 + index * 12
    const start = readU32(bytes, group)
    const end = readU32(bytes, group + 4)
    if (codePoint >= start && codePoint <= end) {
      return readU32(bytes, group + 8) + codePoint - start !== 0
    }
  }
  return false
}

const fontHasCodePoint = (bytes: Buffer, codePoint: number): boolean => {
  const cmap = readTables(bytes).get('cmap')
  if (!cmap) {
    throw new Error('font must contain cmap table')
  }
  const tableStart = cmap.offset
  const subtables = readU16(bytes, tableStart + 2)
  for (let index = 0; index < subtables; index += 1) {
    const record = tableStart + 4 + index * 8
    const subtable = tableStart + readU32(bytes, record + 4)
    const format = readU16(bytes, subtable)
    if (format === 4 && codePoint <= 0xffff && format4HasCodePoint(bytes, subtable, codePoint)) {
      return true
    }
    if (format === 12 && format12HasCodePoint(bytes, subtable, codePoint)) {
      return true
    }
  }
  return false
}

test('egui font setup makes Geist subsets primary with on-demand Japanese and symbol fallbacks', () => {
  assert.deepEqual({
    usesEmptyDefinitions: /FontDefinitions::empty\(\)/.test(fontSource),
    usesGeistSubsets: /assets\/subsets\/Geist-Regular\.ttf/.test(fontSource),
    usesSymbolSubset: /assets\/subsets\/QniSymbolFallback-Regular\.ttf/.test(fontSource),
    avoidsBundledHack: !/HACK_REGULAR/.test(fontSource),
    wasmOmitsStaticJapanese: /#\[cfg\(not\(target_arch = "wasm32"\)\)\]\s*pub\(crate\) fn initial_fonts/s.test(fontSource),
  }, {
    usesEmptyDefinitions: true,
    usesGeistSubsets: true,
    usesSymbolSubset: true,
    avoidsBundledHack: true,
    wasmOmitsStaticJapanese: true,
  })
})

// QNI Japanese fallback is a CP932/JIS subset generated from Noto Sans CJK JP
// Regular: served alongside wasm and fetched on demand when Japanese text is present.
test('Japanese fallback asset covers circuit names', () => {
  const glyphs = ['日', '本', '語', '量', '子', '回', '路', '髙', '﨑', 'あ', 'ア', 'ー']
  assert.deepEqual({
    assetIsSubsetSize: japaneseFallbackBytes.length > 3_000_000,
    sourceReferencesAsset: /QniJapaneseFallback-Regular\.otf/.test(fontSource),
    missingGlyphs: glyphs.filter((glyph) => !fontHasCodePoint(japaneseFallbackBytes, glyph.codePointAt(0)!)),
  }, {
    assetIsSubsetSize: true,
    sourceReferencesAsset: true,
    missingGlyphs: [],
  })
})

test('symbol fallback subset covers angle brackets and Greek/UI glyphs missing from Geist', () => {
  const glyphs = ['⟨', '⟩', 'Φ', 'θ', 'φ', '▾', '◦']
  assert.deepEqual({
    isSmallSubset: symbolFallbackBytes.length < 16_000,
    missingGlyphs: glyphs.filter((glyph) => !fontHasCodePoint(symbolFallbackBytes, glyph.codePointAt(0)!)),
  }, {
    isSmallSubset: true,
    missingGlyphs: [],
  })
})

test('Geist Mono subset is checked in and used for the popup glyph atlas', () => {
  assert.deepEqual({
    isSmallSubset: geistMonoBytes.length < 40_000,
    ttfHeader: [...geistMonoBytes.subarray(0, 4)],
    atlasIncludesSubset: /assets\/subsets\/GeistMono-Regular\.ttf/.test(popupAtlasSource),
    atlasAvoidsHackFallback: !/HACK_REGULAR/.test(popupAtlasSource),
  }, {
    isSmallSubset: true,
    ttfHeader: [0, 1, 0, 0],
    atlasIncludesSubset: true,
    atlasAvoidsHackFallback: true,
  })
})

test('Geist Mono covers every shader-formatted popup value glyph', () => {
  const glyphs = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '+', '−', 'i', '%', '°', 'd', 'B', '∞']
  assert.deepEqual(glyphs.filter((glyph) => !fontHasCodePoint(geistMonoBytes, glyph.codePointAt(0)!)), [])
})

test('ab_glyph stays in build-dependencies and out of runtime dependencies', () => {
  const cargo = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8')
  const runtimeDeps = cargo.split('[dependencies]')[1]?.split(/^\[/m)[0] ?? ''
  assert.equal(/\bab_glyph\b/.test(runtimeDeps), false)
})

const collectAllProdCjkChars = (dir: string, acc = new Set<string>()): Set<string> => {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name)
    if (entry.isDirectory()) {
      collectAllProdCjkChars(full, acc)
    } else if (entry.name.endsWith('.rs') && !entry.name.endsWith('tests.rs')) {
      const prod = fs.readFileSync(full, 'utf8').split(/#\[cfg\([^)]*\btest\b/)[0] ?? ''
      for (const line of prod.split(/\r?\n/)) {
        const code = line.split('//')[0] ?? ''
        for (const ch of code) {
          if ((ch.codePointAt(0) ?? 0) >= 0x3000) acc.add(ch)
        }
      }
    }
  }
  return acc
}

test('embedded CJK UI subsets cover every production CJK glyph across src/', () => {
  const missing = [...collectAllProdCjkChars(path.join(root, 'src'))]
    .sort()
    .filter((glyph) => {
      const cp = glyph.codePointAt(0)!
      return !fontHasCodePoint(uiJaBytes, cp) && !fontHasCodePoint(uiZhBytes, cp)
    })
  assert.deepEqual(missing, [])
})

test('embedded CJK UI subsets stay compact', () => {
  assert.equal(uiJaBytes.length < 64_000 && uiZhBytes.length < 64_000, true)
})

export {}
