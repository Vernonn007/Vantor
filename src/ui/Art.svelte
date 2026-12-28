<script lang="ts">
  import { artFor, artUrl, type ArtSize } from '../lib/api'
  let { id, size = 'full', alt = '', lazy = true, vt = '', fade = true, under }: { id: string | null | undefined; size?: ArtSize; alt?: string; lazy?: boolean; vt?: string; fade?: boolean; under?: ArtSize } = $props()
  let ok = $state(false)
  let w = $state(0)
  // 'full' means as sharp as this sleeve can show, which is only the original when it is drawn large.
  const want = $derived(size === 'full' ? (w ? artFor(w) : null) : size)
  const src = $derived(want ? artUrl(id ?? null, want) : undefined)
</script>
<div class="art" bind:clientWidth={w} style:view-transition-name={vt || null}>
  {#if id}
    <!-- A size that is already on screen elsewhere, so a sleeve that flies here is never empty on the way. -->
    {#if under}<img class="on" src={artUrl(id, under)} alt="" decoding="sync" />{/if}
    <!-- The 600 px file sits underneath while the original loads, so a cover never blinks. -->
    {#if want === 'full'}<img class="on" src={artUrl(id, 600)} alt="" decoding="async" />{/if}
    <img {src} {alt} loading={lazy ? 'lazy' : 'eager'} decoding="async" draggable="false" class:on={ok || !fade} onload={() => (ok = true)} />
  {:else}
    <svg viewBox="0 0 100 100" role="img" aria-label="No artwork"><circle cx="50" cy="50" r="33" /><circle cx="50" cy="50" r="12" /><circle cx="50" cy="50" r="1.500" /></svg>
  {/if}
</div>
<style>
  .art { position: relative; width: 100%; aspect-ratio: 1; background: color-mix(in oklab, var(--surround), var(--s-ink) 9%); border-radius: var(--r-art); overflow: hidden; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 260ms var(--std); }
  img.on { opacity: 1; }
  svg { width: 100%; height: 100%; fill: none; stroke: var(--s-ink2); stroke-width: .8; opacity: .55; }
</style>
