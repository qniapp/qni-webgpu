export {}

const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const path = require('node:path')
const test = require('node:test')

const repoRoot = path.resolve(__dirname, '../../..')
const CHECKED_ROOTS = ['apps/', 'scripts/', 'test-node/']
const EXCLUDED_PREFIXES = ['apps/web/vendor/']
const CHECKED_EXTENSIONS = new Set(['.rs', '.ts', '.js', '.mjs', '.cjs', '.wgsl', '.css', '.py'])

const ALLOWED_DIRECTIVE = /^(?:SAFETY:|GENERATED_ARITHMETIC_INDEX$|@ts-(?:expect-error|ignore|nocheck|check)\b|eslint-(?:disable|enable)\b|SPDX-License-Identifier:|noqa\b|type:\s*ignore\b|pragma:\s*no\s+cover\b)/

type CommentHit = { line: number; text: string }

const isAllowedComment = (raw: string, line: number, isPython: boolean): boolean => {
  if (line === 1 && raw.startsWith('#!')) return true
  let body = raw
  if (isPython) {
    body = raw.slice(1).trim()
  } else if (raw.startsWith('//')) {
    body = raw.replace(/^\/+!?/, '').trim()
  } else if (raw.startsWith('/*')) {
    body = raw.slice(2, -2).trim()
  }
  return ALLOWED_DIRECTIVE.test(body)
}

const lineNumberAt = (source: string, index: number): number => {
  let line = 1
  for (let i = 0; i < index; i++) {
    if (source.charCodeAt(i) === 10) line++
  }
  return line
}

const findRustOrWgslComments = (source: string, isRust: boolean): CommentHit[] => {
  const hits: CommentHit[] = []
  const n = source.length
  let i = 0

  while (i < n) {
    const ch = source[i]
    const next = source[i + 1]

    if (isRust && (ch === 'r' || ((ch === 'b' || ch === 'c') && next === 'r'))) {
      let j = ch === 'r' ? i + 1 : i + 2
      let hashes = 0
      while (j < n && source[j] === '#') {
        hashes++
        j++
      }
      if (source[j] === '"') {
        const prev = i > 0 ? source[i - 1] : ''
        if (!/[A-Za-z0-9_]/.test(prev)) {
          j++
          const closer = '"' + '#'.repeat(hashes)
          const end = source.indexOf(closer, j)
          i = end === -1 ? n : end + closer.length
          continue
        }
      }
    }

    if (ch === '"') {
      i++
      while (i < n) {
        if (source[i] === '\\') {
          i += 2
        } else if (source[i] === '"') {
          i++
          break
        } else {
          i++
        }
      }
      continue
    }

    if (isRust && ch === "'") {
      if (next === '\\') {
        i += 2
        while (i < n && source[i] !== "'") i++
        if (i < n) i++
        continue
      }
      if (i + 2 < n && source[i + 2] === "'") {
        i += 3
        continue
      }
      i++
      continue
    }

    if (ch === '/' && next === '/') {
      const start = i
      while (i < n && source[i] !== '\n') i++
      const text = source.slice(start, i)
      const line = lineNumberAt(source, start)
      if (!isAllowedComment(text, line, false)) hits.push({ line, text })
      continue
    }

    if (ch === '/' && next === '*') {
      const start = i
      i += 2
      let depth = 1
      while (i < n && depth > 0) {
        if (source[i] === '/' && source[i + 1] === '*') {
          depth++
          i += 2
        } else if (source[i] === '*' && source[i + 1] === '/') {
          depth--
          i += 2
        } else {
          i++
        }
      }
      const text = source.slice(start, i)
      const line = lineNumberAt(source, start)
      if (!isAllowedComment(text, line, false)) hits.push({ line, text })
      continue
    }

    i++
  }

  return hits
}

const REGEX_PREV_KEYWORDS = new Set([
  'return', 'throw', 'case', 'in', 'of', 'typeof', 'void', 'delete', 'await', 'yield', 'new', 'else', 'do',
])

const canStartRegex = (prevToken: string): boolean => {
  if (!prevToken) return true
  if (REGEX_PREV_KEYWORDS.has(prevToken)) return true
  const last = prevToken[prevToken.length - 1]
  return '([{,;:&=|?!+-*%<>^~'.includes(last) || prevToken === '=>'
}

const findJsOrTsComments = (source: string): CommentHit[] => {
  const hits: CommentHit[] = []
  const n = source.length
  let i = 0
  let prevToken = ''
  const templateBraceDepths: number[] = []

  const scanTemplateTail = () => {
    while (i < n) {
      if (source[i] === '\\') {
        i += 2
      } else if (source[i] === '`') {
        i++
        prevToken = '`'
        return
      } else if (source[i] === '$' && source[i + 1] === '{') {
        i += 2
        templateBraceDepths.push(0)
        prevToken = '{'
        return
      } else {
        i++
      }
    }
  }

  while (i < n) {
    const ch = source[i]
    const next = source[i + 1]

    if (ch === ' ' || ch === '\t' || ch === '\r' || ch === '\n') {
      i++
      continue
    }

    if (i === 0 && ch === '#' && next === '!') {
      while (i < n && source[i] !== '\n') i++
      continue
    }

    if (ch === '"' || ch === "'") {
      const quote = ch
      i++
      while (i < n) {
        if (source[i] === '\\') {
          i += 2
        } else if (source[i] === quote) {
          i++
          break
        } else {
          i++
        }
      }
      prevToken = quote
      continue
    }

    if (ch === '`') {
      i++
      scanTemplateTail()
      continue
    }

    if (ch === '{' && templateBraceDepths.length > 0) {
      templateBraceDepths[templateBraceDepths.length - 1]++
      prevToken = '{'
      i++
      continue
    }

    if (ch === '}' && templateBraceDepths.length > 0) {
      const depth = templateBraceDepths[templateBraceDepths.length - 1]
      if (depth === 0) {
        templateBraceDepths.pop()
        i++
        scanTemplateTail()
        continue
      }
      templateBraceDepths[templateBraceDepths.length - 1]--
      prevToken = '}'
      i++
      continue
    }

    if (ch === '/' && next === '/') {
      const start = i
      while (i < n && source[i] !== '\n') i++
      const text = source.slice(start, i)
      const line = lineNumberAt(source, start)
      if (!isAllowedComment(text, line, false)) hits.push({ line, text })
      continue
    }

    if (ch === '/' && next === '*') {
      const start = i
      i += 2
      while (i < n && !(source[i] === '*' && source[i + 1] === '/')) i++
      if (i < n) i += 2
      const text = source.slice(start, i)
      const line = lineNumberAt(source, start)
      if (!isAllowedComment(text, line, false)) hits.push({ line, text })
      continue
    }

    if (ch === '/' && canStartRegex(prevToken)) {
      i++
      let inClass = false
      while (i < n && source[i] !== '\n') {
        if (source[i] === '\\') {
          i += 2
        } else if (source[i] === '[') {
          inClass = true
          i++
        } else if (source[i] === ']') {
          inClass = false
          i++
        } else if (source[i] === '/' && !inClass) {
          i++
          while (i < n && /[a-z]/i.test(source[i])) i++
          break
        } else {
          i++
        }
      }
      prevToken = 'regex'
      continue
    }

    if (/[A-Za-z_$]/.test(ch)) {
      const start = i
      while (i < n && /[A-Za-z0-9_$]/.test(source[i])) i++
      prevToken = source.slice(start, i)
      continue
    }

    if (ch === '=' && next === '>') {
      prevToken = '=>'
      i += 2
      continue
    }

    prevToken = ch
    i++
  }

  return hits
}

const findCssComments = (source: string): CommentHit[] => {
  const hits: CommentHit[] = []
  const n = source.length
  let i = 0

  while (i < n) {
    const ch = source[i]
    if (ch === '"' || ch === "'") {
      const quote = ch
      i++
      while (i < n) {
        if (source[i] === '\\') i += 2
        else if (source[i] === quote) {
          i++
          break
        } else i++
      }
      continue
    }
    if (ch === '/' && source[i + 1] === '*') {
      const start = i
      i += 2
      while (i < n && !(source[i] === '*' && source[i + 1] === '/')) i++
      if (i < n) i += 2
      const text = source.slice(start, i)
      const line = lineNumberAt(source, start)
      if (!isAllowedComment(text, line, false)) hits.push({ line, text })
      continue
    }
    i++
  }

  return hits
}

const findPythonComments = (source: string): CommentHit[] => {
  const hits: CommentHit[] = []
  const n = source.length
  let i = 0

  while (i < n) {
    const ch = source[i]
    if (ch === '"' || ch === "'") {
      const quote = ch
      const triple = source[i + 1] === quote && source[i + 2] === quote
      i += triple ? 3 : 1
      while (i < n) {
        if (source[i] === '\\') {
          i += 2
        } else if (triple) {
          if (source[i] === quote && source[i + 1] === quote && source[i + 2] === quote) {
            i += 3
            break
          }
          i++
        } else if (source[i] === quote || source[i] === '\n') {
          if (source[i] === quote) i++
          break
        } else {
          i++
        }
      }
      continue
    }
    if (ch === '#') {
      const start = i
      while (i < n && source[i] !== '\n') i++
      const text = source.slice(start, i)
      const line = lineNumberAt(source, start)
      if (!isAllowedComment(text, line, true)) hits.push({ line, text })
      continue
    }
    i++
  }

  return hits
}

const findDisallowedComments = (filePath: string, source: string): CommentHit[] => {
  const ext = path.extname(filePath)
  if (ext === '.rs') return findRustOrWgslComments(source, true)
  if (ext === '.wgsl') return findRustOrWgslComments(source, false)
  if (ext === '.css') return findCssComments(source)
  if (ext === '.py') return findPythonComments(source)
  return findJsOrTsComments(source)
}

test('source files contain no disallowed comments', () => {
  const tracked = execFileSync('git', ['ls-files', ...CHECKED_ROOTS], {
    cwd: repoRoot,
    encoding: 'utf8',
  })
    .split('\n')
    .filter(Boolean)
    .filter((file: string) => CHECKED_EXTENSIONS.has(path.extname(file)))
    .filter((file: string) => !EXCLUDED_PREFIXES.some(prefix => file.startsWith(prefix)))

  const violations: string[] = []
  for (const relPath of tracked) {
    const fullPath = path.join(repoRoot, relPath)
    if (!fs.existsSync(fullPath)) continue
    const source = fs.readFileSync(fullPath, 'utf8')
    for (const hit of findDisallowedComments(relPath, source)) {
      const snippet = hit.text.replace(/\s+/g, ' ').slice(0, 60)
      violations.push(`${relPath}:${hit.line}: ${snippet}`)
    }
  }

  assert.deepEqual(violations, [])
})
