import { afterEach, beforeEach, expect, test } from 'bun:test'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'

const cli = resolve(import.meta.dir, '../bin/tauri-plugin-xvelte.js')
const shippedSkill = resolve(import.meta.dir, '../skills/tauri-plugin-xvelte/SKILL.md')
const installedSkill = 'node_modules/@xurxomf/tauri-plugin-xvelte/skills/tauri-plugin-xvelte/SKILL.md'
const codex = '.agents/skills/tauri-plugin-xvelte/SKILL.md'
const claude = '.claude/skills/tauri-plugin-xvelte/SKILL.md'
let app: string

beforeEach(() => {
  app = mkdtempSync(join(tmpdir(), 'tauri-plugin-xvelte-cli-'))
})

afterEach(() => rmSync(app, { recursive: true, force: true }))

function installPackage() {
  const skill = join(app, installedSkill)
  mkdirSync(dirname(skill), { recursive: true })
  copyFileSync(shippedSkill, skill)
}

function run(...args: string[]) {
  return Bun.spawnSync([process.execPath, cli, ...args], { cwd: app })
}

test('installs an idempotent reference for both agents by default', () => {
  installPackage()
  expect(run('skill', 'install').exitCode).toBe(0)
  expect(run('skill', 'install', 'both').exitCode).toBe(0)
  for (const path of [codex, claude]) {
    const target = join(app, path)
    const reference = readFileSync(target, 'utf8')
    const link = /\[the installed Tauri Plugin Xvelte skill\]\(([^)]+)\)/.exec(reference)?.[1]
    expect(link).toBeTruthy()
    expect(resolve(dirname(target), link ?? '')).toBe(join(app, installedSkill))
  }
})

test.each([['codex', codex, claude], ['claude', claude, codex]])(
  'installs only the requested agent (%s)',
  (agent, intended, other) => {
    installPackage()
    expect(run('skill', 'install', agent).exitCode).toBe(0)
    expect(existsSync(join(app, intended))).toBe(true)
    expect(existsSync(join(app, other))).toBe(false)
  },
)

test('preserves a custom skill while installing the other reference', () => {
  installPackage()
  const target = join(app, codex)
  mkdirSync(dirname(target), { recursive: true })
  writeFileSync(target, '# Custom project skill\n')

  const result = run('skill', 'install', 'both')
  expect(result.exitCode).toBe(1)
  expect(result.stderr.toString()).toContain('Existing skill preserved')
  expect(readFileSync(target, 'utf8')).toBe('# Custom project skill\n')
  expect(existsSync(join(app, claude))).toBe(true)
})

test('reports a missing package and rejects an unknown agent', () => {
  expect(run('skill', 'install').stderr.toString()).toContain('Install @xurxomf/tauri-plugin-xvelte')
  expect(run('skill', 'install', 'unknown').exitCode).toBe(1)
  expect(existsSync(join(app, codex))).toBe(false)
  expect(existsSync(join(app, claude))).toBe(false)
})
