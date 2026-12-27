<script>
  import { invoke } from '@tauri-apps/api/core'
  import ArchiveExample from './ArchiveExample.svelte'
  import { setPermissions } from '@xurxomf/tauri-plugin-xvelte'

  let kind = $state('unixMode')
  let mode = $state('600')
  let sid = $state('S-1-5-32-545')
  let access = $state('read')
  let path = $state('')
  let status = $state('')
  let error = $state('')
  let pending = $state(false)

  async function applyPermissions(event) {
    event.preventDefault()
    pending = true
    status = ''
    error = ''
    try {
      path = await invoke('prepare_permissions_example')
      const permissions = kind === 'unixMode'
        ? { kind, mode: Number.parseInt(mode, 8) }
        : { kind, sid, rights: access ? [access] : [] }
      await setPermissions({ path, permissions })
      status = 'Permissions changed.'
    } catch (reason) {
      error = typeof reason === 'object' && reason?.message ? reason.message : String(reason)
    } finally {
      pending = false
    }
  }
</script>

<main class="container">
  <h1>Set file permissions</h1>
  <p>Changes apply to a disposable file in this app's cache.</p>

  <form onsubmit={applyPermissions}>
    <label>
      Permission kind
      <select bind:value={kind}>
        <option value="unixMode">Unix mode</option>
        <option value="windowsAcl">Windows ACL</option>
      </select>
    </label>

    {#if kind === 'unixMode'}
      <label>
        Octal mode
        <input bind:value={mode} required pattern="[0-7]{3}" />
      </label>
    {:else}
      <label>
        Windows SID
        <input bind:value={sid} required />
      </label>
      <label>
        Explicit access
        <select bind:value={access}>
          <option value="read">Read</option>
          <option value="write">Write</option>
          <option value="execute">Execute</option>
          <option value="">Remove explicit access</option>
        </select>
      </label>
    {/if}

    <button type="submit" disabled={pending}>Apply permissions</button>
  </form>

  {#if path}<p>Target <code>{path}</code></p>{/if}
  <p role="status">{pending ? 'Applying permissions…' : status}</p>
  {#if error}<p role="alert">{error}</p>{/if}
  <ArchiveExample />
</main>
