<script>
  import { ping } from '@xurxomf/tauri-plugin-xvelte'

  let result = $state('')
  let error = $state('')
  let pending = $state(false)

  async function runPing() {
    pending = true
    result = ''
    error = ''
    try {
      result = (await ping('Pong!')) ?? 'No value returned'
    } catch (reason) {
      error = String(reason)
    } finally {
      pending = false
    }
  }
</script>

<main class="container">
  <h1>Xvelte Plugin Example</h1>
  <p>Send a request to the Rust plugin through Tauri IPC.</p>
  <button type="button" disabled={pending} onclick={runPing}>Ping</button>
  <p role="status">{pending ? 'Waiting for Rust…' : result}</p>
  {#if error}
    <p role="alert">{error}</p>
  {/if}
</main>
