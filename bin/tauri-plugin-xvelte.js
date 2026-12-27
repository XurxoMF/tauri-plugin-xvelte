#!/usr/bin/env node

import { lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, relative, resolve, sep } from 'node:path'

const skill = 'tauri-plugin-xvelte'
const packageName = '@xurxomf/tauri-plugin-xvelte'
const agentDirectories = { codex: '.agents', claude: '.claude' }

function help() {
  console.log(`Usage: tauri-plugin-xvelte skill install [codex|claude|both]`)
}

function installSkill(agent = 'both') {
  if (agent !== 'both' && !Object.hasOwn(agentDirectories, agent)) {
    throw new Error('Choose codex, claude or both.')
  }

  const root = process.cwd()
  const installed = resolve(root, 'node_modules', packageName, 'skills', skill, 'SKILL.md')
  try {
    readFileSync(installed, 'utf8')
  } catch (error) {
    if (error.code === 'ENOENT') {
      throw new Error(`Install ${packageName} in this project before activating its skill.`, { cause: error })
    }
    throw error
  }

  const directories = agent === 'both' ? Object.values(agentDirectories) : [agentDirectories[agent]]
  for (const directory of directories) {
    const target = resolve(root, directory, 'skills', skill, 'SKILL.md')
    const link = relative(dirname(target), installed).split(sep).join('/')
    const content = `---
name: tauri-plugin-xvelte
description: Integrate the installed Tauri Plugin Xvelte crate and frontend bindings into a Tauri app.
---

Read [the installed Tauri Plugin Xvelte skill](${link}) and follow its instructions. Resolve its references from the installed skill directory.
`

    mkdirSync(dirname(target), { recursive: true })
    try {
      writeFileSync(target, content, { encoding: 'utf8', flag: 'wx' })
      console.log(`Activated ${skill} skill at ${target}`)
    } catch (error) {
      if (error.code !== 'EEXIST') throw error
      if (lstatSync(target).isFile() && readFileSync(target, 'utf8') === content) {
        console.log(`Skill already active at ${target}`)
      } else {
        console.error(`Existing skill preserved at ${target}. Move it before installing the package reference.`)
        process.exitCode = 1
      }
    }
  }
}

const args = process.argv.slice(2)
try {
  if (args.length === 0 || args.includes('--help') || args.includes('-h')) {
    help()
  } else if (args[0] === 'skill' && args[1] === 'install' && args.length <= 3) {
    installSkill(args[2])
  } else {
    help()
    process.exitCode = 1
  }
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error))
  process.exitCode = 1
}
