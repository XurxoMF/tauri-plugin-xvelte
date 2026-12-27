import { afterEach, beforeEach, expect, test } from 'bun:test'
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import { createArchive, extractArchive, listArchive, type ArchiveEntry } from '../guest-js/index'

beforeEach(() => {
  Object.defineProperty(globalThis, 'window', { configurable: true, value: {} })
})

afterEach(() => {
  clearMocks()
  Reflect.deleteProperty(globalThis, 'window')
})

test('creates an archive with a format independent of its filename', async () => {
  const request = {
    format: 'zip',
    path: '/backups/pack.mcpack',
    sources: [{ path: '/files/manifest.json', entryPath: 'manifest.json' }],
  } as const
  const payload = { ...request, sources: [...request.sources] }
  mockIPC((command, args) => {
    expect(command).toBe('plugin:xvelte|create_archive')
    expect(args).toEqual({ payload })
  })
  await createArchive(payload)
})

test('returns listing metadata without changing nullable sizes', async () => {
  const entry: ArchiveEntry = { path: 'backup.tar', kind: 'file', size: null, compressedSize: 41 }
  const request = { format: 'gz', path: '/backups/backup.tar.gz' } as const
  mockIPC((command, args) => {
    expect(command).toBe('plugin:xvelte|list_archive')
    expect(args).toEqual({ payload: request })
    return [entry]
  })
  await expect(listArchive(request)).resolves.toEqual([entry])
})

test('forwards selective extraction and preserves structured IPC errors', async () => {
  const request = {
    format: 'tar',
    path: '/backups/backup.tar',
    destination: '/restore/session',
    entries: ['images/photo.png'],
  } as const
  const payload = { ...request, entries: [...request.entries] }
  const error = { code: 'scope_denied', message: 'The path is outside the permitted scope' }
  mockIPC((command, args) => {
    expect(command).toBe('plugin:xvelte|extract_archive')
    expect(args).toEqual({ payload })
    return Promise.reject(error)
  })
  await expect(extractArchive(payload)).rejects.toEqual(error)
})
