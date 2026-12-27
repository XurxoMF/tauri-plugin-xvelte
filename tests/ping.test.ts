import { afterEach, expect, test } from 'bun:test'
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import { ping } from '../guest-js/index'

const testWindow = {} as Window & typeof globalThis

afterEach(() => {
  clearMocks()
  Reflect.deleteProperty(globalThis, 'window')
})

test('ping sends the plugin command and preserves both non-empty and empty strings', async () => {
  Object.defineProperty(globalThis, 'window', { configurable: true, value: testWindow })
  mockIPC((command, args) => {
    expect(command).toBe('plugin:xvelte|ping')
    expect(args).toEqual({ payload: { value: expectedValue } })
    return { value: expectedValue }
  })

  let expectedValue = 'Pong!'
  expect(await ping(expectedValue)).toBe(expectedValue)

  expectedValue = ''
  expect(await ping(expectedValue)).toBe(expectedValue)
})
