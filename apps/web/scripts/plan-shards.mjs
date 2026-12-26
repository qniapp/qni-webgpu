import { readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const DEFAULT_DURATION_MS = 30_000
const SPLIT_RATIO = 1.10

export function discoverSpecs(testsDir) {
  return readdirSync(testsDir)
    .filter(name => name.endsWith('.spec.ts'))
    .sort()
}

export function loadDurations(durationsPath) {
  try {
    return JSON.parse(readFileSync(durationsPath, 'utf8'))
  } catch {
    return {}
  }
}

export function planShards(specs, durations, totalShards) {
  if (!Number.isInteger(totalShards) || totalShards < 1) {
    throw new Error(`totalShards must be a positive integer, got ${totalShards}`)
  }
  const entries = specs.map(file => ({
    file,
    duration: typeof durations[file] === 'number' && durations[file] > 0 ? durations[file] : DEFAULT_DURATION_MS,
  }))
  const totalMs = entries.reduce((sum, entry) => sum + entry.duration, 0)
  const thresholdMs = (totalMs / totalShards) * SPLIT_RATIO

  const dedicated = []
  const packable = []
  let reservedShards = 0

  entries.sort((a, b) => b.duration - a.duration || a.file.localeCompare(b.file))
  for (const [index, entry] of entries.entries()) {
    const needsPackingSlot = index < entries.length - 1 || packable.length > 0
    const maxAllowedForEntry = totalShards - reservedShards - (needsPackingSlot ? 1 : 0)
    if (entry.duration > thresholdMs && maxAllowedForEntry >= 2) {
      const parts = Math.min(Math.ceil(entry.duration / thresholdMs), maxAllowedForEntry)
      for (let i = 1; i <= parts; i++) {
        dedicated.push({
          files: [entry.file],
          subShard: `${i}/${parts}`,
          estimatedMs: Math.round(entry.duration / parts),
        })
      }
      reservedShards += parts
    } else {
      packable.push(entry)
    }
  }

  const remainingShards = totalShards - reservedShards
  const bins = Array.from({ length: remainingShards }, () => ({
    files: [],
    subShard: null,
    estimatedMs: 0,
  }))

  for (const entry of packable) {
    let lightest = bins[0]
    for (const bin of bins) {
      if (bin.estimatedMs < lightest.estimatedMs) lightest = bin
    }
    lightest.files.push(entry.file)
    lightest.estimatedMs += entry.duration
  }

  for (const bin of bins) bin.files.sort()
  return [...dedicated, ...bins]
}

export function shardPlaywrightArgs(plan) {
  const args = plan.files.map(file => `tests/${file}`)
  if (plan.subShard) args.push(`--shard=${plan.subShard}`)
  return args
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const webDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
  const testsDir = path.join(webDir, 'tests')
  const durationsPath = path.join(testsDir, 'playwright-durations.json')

  const args = process.argv.slice(2)
  const getArg = name => {
    const index = args.indexOf(name)
    return index >= 0 ? args[index + 1] : undefined
  }
  const shard = Number(getArg('--shard'))
  const total = Number(getArg('--total'))
  if (!Number.isInteger(shard) || !Number.isInteger(total) || shard < 1 || shard > total) {
    console.error('Usage: node scripts/plan-shards.mjs --shard <1..N> --total <N>')
    process.exit(1)
  }

  const plans = planShards(discoverSpecs(testsDir), loadDurations(durationsPath), total)
  const selected = plans[shard - 1]
  process.stdout.write(shardPlaywrightArgs(selected).join(' ') + '\n')
}
