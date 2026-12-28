<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import Icon from '../ui/Icon.svelte'
  const w = getCurrentWindow()
</script>
<div class="wb"><button aria-label="Minimise" onclick={() => w.minimize()}><Icon n="min" s={14} /></button><button aria-label="Maximise or restore" onclick={() => w.toggleMaximize()}><Icon n="max" s={14} /></button><button class="x" aria-label="Close" onclick={() => w.close()}><Icon n="close" s={14} /></button></div>
<style>.wb { display: flex; align-self: flex-start; } button { width: 42px; height: 32px; display: grid; place-items: center; color: var(--ink2); } button:hover { background: var(--wash); color: var(--ink); } .x:hover { background: #c42b1c; color: #fff; }</style>
