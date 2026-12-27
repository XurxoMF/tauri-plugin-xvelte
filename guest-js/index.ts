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

export type ArchiveFormat = 'zip' | 'tar' | 'gz'

export interface ListArchiveRequest {
  format: ArchiveFormat
  /** Absolute path. The file extension may differ from the format. */
  path: string
}

export interface ArchiveSource {
  path: string
  /** Relative path inside the archive. Defaults to the source basename. */
  entryPath?: string
}

export interface CreateArchiveRequest extends ListArchiveRequest {
  sources: ArchiveSource[]
}

export interface ExtractArchiveRequest extends ListArchiveRequest {
  /** Absolute path of a new output directory. Its parent must exist. */
  destination: string
  /** Exact entry paths to extract. Omit for all entries. */
  entries?: string[]
}

export interface ArchiveEntry {
  path: string
  kind: 'file' | 'directory' | 'unsupported'
  size: number | null
  compressedSize: number | null
}

/** Lists the entry metadata without extracting contents. */
export function listArchive(request: ListArchiveRequest): Promise<ArchiveEntry[]> {
  return invoke<ArchiveEntry[]>('plugin:xvelte|list_archive', { payload: request })
}

/** Creates an archive at the exact requested path. */
export function createArchive(request: CreateArchiveRequest): Promise<void> {
  return invoke<void>('plugin:xvelte|create_archive', { payload: request })
}

/** Extracts all or selected archive entries into a new directory. */
export function extractArchive(request: ExtractArchiveRequest): Promise<void> {
  return invoke<void>('plugin:xvelte|extract_archive', { payload: request })
}
