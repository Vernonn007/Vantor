<script lang="ts">
  import { lib } from '../lib/library.svelte'
</script>
<div class="e">{#if lib.scan}<h2 class="display">Reading your music</h2><p class="dim num">{lib.scan.done} of {lib.scan.total || '…'}</p>
  {:else}<h2 class="display">No music here yet</h2><p class="dim">{lib.folders.length ? `VANTOR looks in ${lib.folders.join(', ')}.` : 'Add a folder and VANTOR will list everything in it.'}</p><button class="key text" onclick={() => lib.addFolder()}>Add a folder</button>{/if}</div>
<style>.e { height: 100%; display: grid; place-content: center; justify-items: center; gap: 12px; text-align: center; padding: 32px; } h2 { font-size: var(--x5); }</style>
