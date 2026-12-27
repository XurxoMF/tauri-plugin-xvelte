import { invoke } from '@tauri-apps/api/core'

export async function ping(value: string): Promise<string | null> {
  const response = await invoke<{ value: string | null }>('plugin:xvelte|ping', {
    payload: { value },
  })
  return response.value
}
