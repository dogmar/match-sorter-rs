// Records upstream match-sorter's own test suite as golden fixtures.
//
//   node scripts/extract-fixtures.mjs <upstream checkout> <work dir with node_modules> <version> [cases.json]
//
// It bundles upstream's `src/__tests__/index.ts` with its `'../'` import pointed
// at a recorder, runs it under a small stand-in for jest, and writes every call
// the tests make to `matchSorter` / `matchSorterWithRankInfo` to stdout as JSON:
// the inputs and upstream's actual ranked output. Each upstream assertion still
// runs, so a fixture is only written for a suite that passes upstream.
//
// Functions in options (key callbacks, baseSort, sorter) are written as
// {"$fn": "<source with whitespace collapsed>"}; tests/upstream.rs maps each source to
// a Rust equivalent, so a new callback upstream shows up as a failing case.
//
// `cases.json` holds extra inputs of our own, for behaviour upstream's tests
// don't pin down (diacritics, collation, UTF-16). They are run through upstream
// too and written alongside under "cases", with upstream's output.

import {mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {join, resolve} from 'node:path'
import {pathToFileURL} from 'node:url'
import {isDeepStrictEqual} from 'node:util'
import {createRequire} from 'node:module'

const [upstreamArg, workArg, version, casesArg] = process.argv.slice(2)
if (!upstreamArg || !workArg || !version) {
  console.error(
    'usage: extract-fixtures.mjs <upstream checkout> <work dir> <version> [cases.json]',
  )
  process.exit(2)
}
const upstreamDir = resolve(upstreamArg)
const workDir = resolve(workArg)

const buildDir = join(workDir, 'build')
mkdirSync(buildDir, {recursive: true})

const testSource = readFileSync(
  join(upstreamDir, 'src/__tests__/index.ts'),
  'utf8',
)
const importPattern = /from\s+'\.\.\/?'/g
if (!importPattern.test(testSource)) {
  throw new Error("upstream tests no longer import from '../'")
}
writeFileSync(
  join(buildDir, 'tests.ts'),
  testSource.replace(importPattern, "from './recorder.js'"),
)

writeFileSync(
  join(buildDir, 'recorder.js'),
  `import * as upstream from ${JSON.stringify(join(upstreamDir, 'src/index.ts'))}
export * from ${JSON.stringify(join(upstreamDir, 'src/index.ts'))}
function record(fn, items, value, options) {
  const ranked = upstream.matchSorterWithRankInfo(items, value, options)
  globalThis.__record({
    fn,
    items,
    value,
    options,
    result: ranked.map(r => ({
      index: r.index,
      rankedValue: r.rankedValue,
      rank: r.rank,
      keyIndex: r.keyIndex,
      keyThreshold: r.keyThreshold,
    })),
  })
  return ranked
}
export function matchSorter(items, value, options) {
  return record('matchSorter', items, value, options).map(r => r.item)
}
export function matchSorterWithRankInfo(items, value, options) {
  return record('matchSorterWithRankInfo', items, value, options)
}
`,
)

const require = createRequire(join(workDir, 'package.json'))
const esbuild = require('esbuild')
const outDir = join(buildDir, 'out')
await esbuild.build({
  entryPoints: [join(buildDir, 'tests.ts'), join(buildDir, 'recorder.js')],
  outdir: outDir,
  outExtension: {'.js': '.mjs'},
  bundle: true,
  format: 'esm',
  platform: 'node',
  nodePaths: [join(workDir, 'node_modules')],
  // upstream's tsconfig extends a dev dependency that isn't installed
  tsconfigRaw: {},
  logLevel: 'warning',
})

// --- a stand-in for the parts of jest the suite uses ---

const tests = []
const prefixes = []
const fullTitle = title => [...prefixes, title].join(' > ')

function test(title, fn) {
  tests.push({title: fullTitle(title), fn})
}
test.only = test
test.skip = (title, fn) => tests.push({title: fullTitle(title), fn, skip: true})
test.each = rows => (title, fn) => {
  for (const row of rows) {
    const args = Array.isArray(row) ? row : [row]
    let i = 0
    const name = title.replace(/%[sdpj]/g, () => String(args[i++]))
    test(name, () => fn(...args))
  }
}
function describe(title, fn) {
  prefixes.push(title)
  try {
    fn()
  } finally {
    prefixes.pop()
  }
}

const SOURCE = Symbol('source')
const jest = {
  fn(impl = () => undefined) {
    const mock = function (...args) {
      mock.mock.calls.push(args)
      return impl.apply(this, args)
    }
    mock.mock = {calls: []}
    mock[SOURCE] = impl.toString()
    return mock
  },
}

function dropUndefined(value) {
  if (Array.isArray(value)) return value.map(dropUndefined)
  if (value && typeof value === 'object') {
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, v]) => v !== undefined)
        .map(([k, v]) => [k, dropUndefined(v)]),
    )
  }
  return value
}

function matchers(actual, negate) {
  const check = (pass, message) => {
    if (pass === negate) throw new Error(`${negate ? 'not ' : ''}${message}`)
  }
  const known = {
    toEqual(expected) {
      check(
        isDeepStrictEqual(dropUndefined(actual), dropUndefined(expected)),
        `toEqual\n  actual:   ${JSON.stringify(actual)}\n  expected: ${JSON.stringify(expected)}`,
      )
    },
    toHaveBeenCalled() {
      check(actual.mock.calls.length > 0, 'toHaveBeenCalled')
    },
  }
  return new Proxy(known, {
    get(target, name) {
      if (name === 'not' && !negate) return matchers(actual, true)
      if (name in target) return target[name]
      throw new Error(`extract-fixtures.mjs does not support matcher ${String(name)}`)
    },
  })
}
const expect = actual => matchers(actual, false)

Object.assign(globalThis, {test, it: test, describe, expect, jest})

// --- run ---

let current = null
globalThis.__record = call => {
  if (!current) throw new Error('matchSorter called outside a test')
  current.calls.push(JSON.parse(JSON.stringify(call, replacer)))
}

function replacer(_key, value) {
  if (typeof value === 'function') {
    return {$fn: (value[SOURCE] ?? value.toString()).replace(/\s+/g, ' ')}
  }
  if (typeof value === 'number' && !Number.isFinite(value)) {
    return {$num: String(value)}
  }
  return value
}

await import(pathToFileURL(join(outDir, 'tests.mjs')).href)

const fixtures = []
for (const {title, fn, skip} of tests) {
  if (skip) continue
  current = {title, calls: []}
  try {
    await fn()
  } catch (error) {
    console.error(`upstream test failed against upstream code: ${title}`)
    throw error
  }
  if (current.calls.length === 0) {
    throw new Error(`upstream test made no matchSorter calls: ${title}`)
  }
  fixtures.push(current)
}

const cases = []
if (casesArg) {
  const recorder = await import(pathToFileURL(join(outDir, 'recorder.mjs')).href)
  for (const {title, items, value, options} of JSON.parse(
    readFileSync(resolve(casesArg), 'utf8'),
  )) {
    current = {title, calls: []}
    recorder.matchSorterWithRankInfo(items, value, options)
    cases.push(current)
  }
}
current = null

process.stdout.write(
  JSON.stringify({upstream: version, tests: fixtures, cases}, null, 2) + '\n',
)
