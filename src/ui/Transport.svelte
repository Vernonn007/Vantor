<script lang="ts">
  import { player } from '../lib/player.svelte'
  import Icon from './Icon.svelte'
  let { size = 48, modes = true }: { size?: number; modes?: boolean } = $props()
  const s = $derived(player.s)
</script>
<div class="tr" style:--z="{size}px">
  {#if modes}<button class="flat" class:on={s.shuffle} aria-pressed={s.shuffle} aria-label="Shuffle" title="Shuffle" onclick={() => player.shuffle()}><Icon n="shuffle" /></button>{/if}
  <button class="key side" aria-label="Previous" title="Previous" onclick={() => player.prev()}><Icon n="prev" s={size * 0.36} /></button>
  <button class="key main" aria-label={s.playing ? 'Pause' : 'Play'} title={s.playing ? 'Pause' : 'Play'} onclick={() => player.toggle()}>{#key s.playing}<span class="g"><Icon n={s.playing ? 'pause' : 'play'} s={size * 0.44} /></span>{/key}</button>
  <button class="key side" aria-label="Next" title="Next" onclick={() => player.next()}><Icon n="next" s={size * 0.36} /></button>
  {#if modes}<button class="flat" class:on={s.repeat !== 'off'} aria-label="Repeat: {s.repeat}" title={{ off: 'Repeat is off', all: 'Repeating the queue', one: 'Repeating this track' }[s.repeat]} onclick={() => player.repeat()}><Icon n={s.repeat === 'one' ? 'one' : 'repeat'} /></button>{/if}
</div>
<style>
  .tr { display: flex; align-items: center; gap: calc(var(--z) * .24); }
  .main, .side { background: var(--key); box-shadow: var(--chamfer), var(--control-edge); } .main { width: var(--z); height: var(--z); border-radius: 50%; } .main:not(:active) { box-shadow: var(--chamfer), var(--control-edge), var(--bezel); } .main:active, .side:active { box-shadow: inset 0 2px 5px rgba(0,0,0,.45), 0 0 0 1px rgba(0,0,0,.5); } .side { width: calc(var(--z) * .78); height: calc(var(--z) * .78); border-radius: 50%; }
  .g { display: block; animation: g var(--d-button) var(--out); } @keyframes g { from { opacity: 0; transform: scale(.8); } }
</style>
