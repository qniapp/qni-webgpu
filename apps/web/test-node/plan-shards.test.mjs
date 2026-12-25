import assert from 'node:assert/strict'
import path from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'
import { discoverSpecs, loadDurations, planShards, shardPlaywrightArgs } from '../scripts/plan-shards.mjs'

const testsDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../tests')
const durationsPath = path.join(testsDir, 'playwright-durations.json')

test('18-shard plan covers every spec file completely and disjointly', () => {
  const specs = discoverSpecs(testsDir)
  const plans = planShards(specs, loadDurations(durationsPath), 18)
  const wholeFiles = []
  const subSharded = new Map()
  let invalidSubShard = false

  for (const plan of plans) {
    if (plan.subShard) {
      if (plan.files.length !== 1) invalidSubShard = true
      const [file] = plan.files
      const [index, total] = plan.subShard.split('/').map(Number)
      const list = subSharded.get(file) ?? { total, indices: [] }
      list.indices.push(index)
      subSharded.set(file, list)
    } else {
      wholeFiles.push(...plan.files)
    }
  }

  const covered = [...wholeFiles]
  for (const [file, { total, indices }] of subSharded) {
    const expected = Array.from({ length: total }, (_, i) => i + 1)
    if (JSON.stringify([...indices].sort((a, b) => a - b)) !== JSON.stringify(expected)) {
      invalidSubShard = true
    }
    covered.push(file)
  }

  assert.deepEqual(
    { shardCount: plans.length, invalidSubShard, covered: covered.sort() },
    { shardCount: 18, invalidSubShard: false, covered: [...specs].sort() },
  )
})

test('18-shard plan keeps estimated single-worker duration balanced', () => {
  const specs = discoverSpecs(testsDir)
  const plans = planShards(specs, loadDurations(durationsPath), 18)
  const maxMs = Math.max(...plans.map(plan => plan.estimatedMs))
  assert.ok(maxMs <= 300_000, `expected max single-worker shard <= 300s, got ${maxMs}ms`)
})

test('shardPlaywrightArgs formats sub-sharded and multi-file entries', () => {
  assert.deepEqual(
    {
      sub: shardPlaywrightArgs({ files: ['web-parity-control.spec.ts'], subShard: '1/2', estimatedMs: 100 }),
      multi: shardPlaywrightArgs({ files: ['a.spec.ts', 'b.spec.ts'], subShard: null, estimatedMs: 100 }),
    },
    {
      sub: ['tests/web-parity-control.spec.ts', '--shard=1/2'],
      multi: ['tests/a.spec.ts', 'tests/b.spec.ts'],
    },
  )
})
