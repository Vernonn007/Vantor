<script lang="ts">
  import { untrack } from 'svelte'
  import { design } from '../lib/design.svelte'
  import { lib, shelve, type Shelf } from '../lib/library.svelte'
  import { player } from '../lib/player.svelte'
  import { nav } from '../lib/nav.svelte'
  import type { Album } from '../lib/api'
  import CoverFlow from '../ui/CoverFlow.svelte'
  import Songs from '../ui/Songs.svelte'
  import Empty from './Empty.svelte'
  let albums = $state.raw(shelve(lib.albums, lib.shelf)) // a stable shelf: background scans must not move sleeves under your hand
  const start = Math.max(0, untrack(() => albums).findIndex((a) => player.track && a.tracks.some((t) => t.id === player.track!.id)))
  let cur = $state.raw<Album | undefined>(untrack(() => albums)[start])
  // The first scan fills an empty shelf; after that it stays put.
  $effect(() => { if (lib.albums.length && !untrack(() => albums.length)) { albums = shelve(lib.albums, lib.shelf); cur = albums[0] } })
  const order = (by: Shelf) => { if (by !== lib.shelf) nav.change(() => { lib.setShelf(by); albums = shelve(albums, by) }) }
  const split = $derived(design.t.layout === 'classic' || design.t.layout === 'studio')
</script>
{#if !albums.length}<Empty />
{:else}<div class="f" class:split class:inset={design.t.layout === 'audiophile'}><div class="s"><CoverFlow {albums} {start} compact={split} by={lib.shelf} {order} change={(a) => (cur = a)} /></div>
  {#if split && cur}<div class="l"><Songs tracks={cur.tracks} /></div>{/if}</div>{/if}
<style>
  .f { height: 100%; display: grid; grid-template-rows: 1fr; } .split { grid-template-rows: 62fr 38fr; } .s, .l { min-height: 0; min-width: 0; } .l { padding: 0 8px; }
  .split .s { box-shadow: inset 0 0 0 1px var(--line); } .inset .s { border-radius: var(--r-m); overflow: hidden; box-shadow: var(--panel-edge); }
</style>
