<script lang="ts">
  import { fix } from '../lib/fix.svelte'
  import { lib } from '../lib/library.svelte'
  import { menu } from '../lib/menu.svelte'
  import { nav } from '../lib/nav.svelte'
  import { player } from '../lib/player.svelte'
  let w = $state(0), h = $state(0), name = $state(''), naming = $state(false), el: HTMLElement | undefined = $state()
  const m = $derived(menu.at), ids = $derived(m?.tracks.map((t) => t.id) ?? []), one = $derived(m?.tracks.length === 1 ? lib.byId.get(m.tracks[0].id) : undefined)
  $effect(() => { if (m) { naming = false; name = ''; const back = document.activeElement as HTMLElement | null; requestAnimationFrame(() => el?.querySelector<HTMLElement>('button')?.focus({ preventScroll: true })); return () => back?.focus?.({ preventScroll: true }) } })
  const run = (f: () => unknown) => () => { f(); menu.close() }
  const key = (e: KeyboardEvent) => { if (!m) return; if (e.key === 'Escape') { e.stopPropagation(); menu.close() } const d = { ArrowDown: 1, ArrowUp: -1 }[e.key]; if (d) { e.preventDefault(); e.stopPropagation(); const b = [...el!.querySelectorAll('button')]; b[(b.indexOf(document.activeElement as any) + d + b.length) % b.length].focus() } }
</script>
<svelte:window onkeydowncapture={key} onblur={() => menu.close()} />
{#if m}
  <div class="veil" role="presentation" onpointerdown={() => menu.close()} oncontextmenu={(e) => { e.preventDefault(); menu.close() }}></div>
  <div class="menu panel" role="menu" tabindex="-1" bind:this={el} bind:offsetWidth={w} bind:offsetHeight={h} style:left="{Math.max(8, Math.min(m.x, innerWidth - w - 8))}px" style:top="{Math.max(8, Math.min(m.y, innerHeight - h - 8))}px">
    <button role="menuitem" onclick={run(() => player.play(ids))}>Play</button>
    <button role="menuitem" onclick={run(() => player.add(ids, true))}>Play next</button>
    <button role="menuitem" onclick={run(() => player.add(ids))}>Add to queue</button>
    {#if one}<hr /><button role="menuitem" onclick={run(() => lib.fav(one.id))}>{one.fav ? 'Remove from favourites' : 'Add to favourites'}</button><button role="menuitem" onclick={run(() => nav.go({ view: 'library', tab: 'albums', album: lib.albumOf.get(one.id)!.key }))}>Show album</button><button role="menuitem" onclick={run(() => nav.go({ view: 'library', tab: 'folders', folder: one.path.slice(0, one.path.lastIndexOf('\\')) }))}>Show folder</button>{/if}
    {#if one || (m.tracks.length && m.tracks.every((t) => lib.albumOf.get(t.id) === lib.albumOf.get(m.tracks[0].id)))}<button role="menuitem" onclick={run(() => fix.open(m.tracks))}>Fix details</button>{/if}
    <hr />
    {#each lib.playlists as p (p.id)}{#if p.id !== m.playlist}<button role="menuitem" onclick={run(() => lib.playlist('add', { id: p.id, tracks: ids }))}>Add to {p.name}</button>{/if}{/each}
    {#if naming}<form onsubmit={(e) => { e.preventDefault(); if (name.trim()) run(() => lib.playlist('create', { name: name.trim(), tracks: ids }))() }}><input class="field" bind:value={name} placeholder="Playlist name" aria-label="Playlist name" {@attach (n) => (n as HTMLInputElement).focus()} /></form>
    {:else}<button role="menuitem" onclick={() => (naming = true)}>Add to a new playlist</button>{/if}
    {#if m.playlist != null}<hr /><button role="menuitem" onclick={run(() => { const p = lib.playlists.find((x) => x.id === m.playlist)!; return lib.playlist('set', { id: p.id, tracks: p.tracks.filter((x) => !ids.includes(x)) }) })}>Remove from this playlist</button>{/if}
  </div>
{/if}
<style>
  .veil { position: fixed; inset: 0; z-index: 90; } .menu { position: fixed; z-index: 91; min-width: 200px; max-width: 300px; max-height: 70vh; overflow: auto; padding: 5px; border-radius: var(--r-m); box-shadow: var(--panel-edge), 0 18px 50px -10px rgba(0,0,0,.6); animation: m 130ms var(--out); outline: none; } @keyframes m { from { opacity: 0; transform: translateY(-5px); } }
  button { display: block; width: 100%; padding: 7px 11px; border-radius: var(--r-s); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } button:hover, button:focus-visible { background: var(--wash); outline: none; } hr { border: 0; height: 1px; background: var(--line); margin: 5px 8px; } .field { width: 100%; }
</style>
