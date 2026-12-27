<script>
  import { invoke } from '@tauri-apps/api/core'
  import { createArchive, extractArchive, listArchive } from '@xurxomf/tauri-plugin-xvelte'

  /** @type {import('@xurxomf/tauri-plugin-xvelte').ArchiveFormat} */
  let format = $state('zip')
  /** @type {{ request: import('@xurxomf/tauri-plugin-xvelte').ListArchiveRequest, destination: string } | undefined} */
  let session = $state()
  /** @type {import('@xurxomf/tauri-plugin-xvelte').ArchiveEntry[]} */
  let entries = $state([])
  /** @type {string[]} */
  let selected = $state([])
  let status = $state('')
  let error = $state('')
  let pending = $state(false)
  let extracted = $state(false)

  /** @param {() => Promise<void>} action */
  async function run(action) {
    pending = true
    status = ''
    error = ''
    try {
      await action()
    } catch (reason) {
      error = typeof reason === 'object' && reason && 'message' in reason
        ? String(reason.message)
        : String(reason)
    } finally {
      pending = false
    }
  }

  async function create() {
    await run(async () => {
      session = undefined
      entries = []
      selected = []
      extracted = false
      /** @type {[string, string, string]} */
      const [source, path, destination] = await invoke('prepare_archive_example')
      const request = { format, path }
      await createArchive({ ...request, sources: [{ path: source, entryPath: 'example.txt' }] })
      entries = await listArchive(request)
      session = { request, destination }
      status = `Created ${path}`
    })
  }

  /** @param {string[] | undefined} selection */
  async function extract(selection) {
    const current = session
    if (!current) return

    await run(async () => {
      await extractArchive({ ...current.request, destination: current.destination, entries: selection })
      extracted = true
      status = `Extracted to ${current.destination}`
    })
  }
</script>

<section>
  <h2>Archives</h2>

  <label>
    Format
    <select bind:value={format} disabled={pending}>
      <option value="zip">ZIP</option>
      <option value="tar">TAR</option>
      <option value="gz">GZIP</option>
    </select>
  </label>
  <button type="button" disabled={pending} onclick={create}>Create and list archive</button>

  {#if session}
    <ul>
      {#each entries as entry (entry.path)}
        <li>
          <label>
            <input type="checkbox" value={entry.path} bind:group={selected} disabled={pending || extracted} />
            <code>{entry.path}</code>
          </label>
        </li>
      {/each}
    </ul>
    <button type="button" disabled={pending || extracted || selected.length === 0} onclick={() => extract(selected)}>
      Extract selected
    </button>
    <button type="button" disabled={pending || extracted} onclick={() => extract(undefined)}>
      Extract all
    </button>
  {/if}
  <p role="status">{pending ? 'Working…' : status}</p>
  {#if error}<p role="alert">{error}</p>{/if}
</section>
