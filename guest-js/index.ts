import { invoke } from '@tauri-apps/api/core'

export type WindowsAccess = 'read' | 'write' | 'execute'

export type PermissionChange =
  | { kind: 'unixMode'; mode: number }
  | { kind: 'windowsAcl'; sid: string; rights: WindowsAccess[] }

export interface SetPermissionsRequest {
  path: string
  permissions: PermissionChange
}

/** Changes permissions on one existing file or directory in the command's allowed scope. */
export async function setPermissions(request: SetPermissionsRequest): Promise<void> {
  await invoke<void>('plugin:xvelte|set_permissions', { payload: request })
}
