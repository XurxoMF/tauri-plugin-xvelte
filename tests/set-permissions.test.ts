import { afterEach, beforeEach, expect, test } from 'bun:test'
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import { setPermissions, type SetPermissionsRequest } from '../guest-js/index'

beforeEach(() => {
  Object.defineProperty(globalThis, 'window', { configurable: true, value: {} })
})

afterEach(() => {
  clearMocks()
  Reflect.deleteProperty(globalThis, 'window')
})

test.each<SetPermissionsRequest>([
  { path: '/app/file', permissions: { kind: 'unixMode', mode: 0o640 } },
  { path: 'C:\\app\\file', permissions: { kind: 'windowsAcl', sid: 'S-1-5-32-545', rights: ['read'] } },
])('forwards the typed permission request %#', async (request) => {
  mockIPC((command, args) => {
    expect(command).toBe('plugin:xvelte|set_permissions')
    expect(args).toEqual({ payload: request })
    return null
  })
  await expect(setPermissions(request)).resolves.toBeUndefined()
})

test('preserves structured IPC failures for the caller', async () => {
  const error = { code: 'scope_denied', message: 'The path is outside the permitted scope' }
  mockIPC(() => Promise.reject(error))
  await expect(setPermissions({ path: '/outside/file', permissions: { kind: 'unixMode', mode: 0o600 } }))
    .rejects.toEqual(error)
})
